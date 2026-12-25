//! The memory card of a PlayStation 2 game played on a PS4 (VMC0.card): 8 MB of
//! pages of 512 bytes, each one followed by 16 bytes that correct its errors.
//!
//! Only what an editor needs: find a file, and write it back at the same size.
//! Everything else on the card stays as it was.
use super::super::common::Raw;
use crate::bail;
use crate::error::{Error, Result};

const MAGIC: &[u8] = b"Sony PS2 Memory Card Format ";
const PAGE: usize = 512;
/// The correction of a page: 3 bytes for each 128, then 4 that are not ours.
const SPARE: usize = 16;
const CORRECTION: usize = 12;
const CLUSTER: usize = 2 * PAGE;
const ENTRY: usize = 512;
const FOLDER: u16 = 0x20;
const EXISTS: u16 = 0x8000;
/// A cluster that has a next one.
const LINKED: u32 = 0x8000_0000;
const LAST: u32 = 0x7FFF_FFFF;

pub struct Card { data: Vec<u8>, page: usize, first: usize }

pub struct File { pub name: String, pub size: usize, folder: bool, start: usize }

/// The 3 bytes that go with 128 bytes.
fn correction(part: &[u8]) -> [u8; 3] {
    let odd = |byte: u8| (byte.count_ones() & 1) as u8;
    let (mut column, mut low, mut high) = (0x77u8, 0x7Fu8, 0x7Fu8);
    for (at, byte) in part.iter().enumerate() {
        column ^= [0x55, 0x33, 0x0F, 0, 0xAA, 0xCC, 0xF0].iter().enumerate().fold(0, |sum, (bit, mask)| sum | odd(byte & mask) << bit);
        if odd(*byte) == 1 {
            low ^= !(at as u8);
            high ^= at as u8;
        }
    }
    [column, low & 0x7F, high]
}

impl Card {
    pub fn open(data: Vec<u8>) -> Result<Self> {
        if !data.starts_with(MAGIC) { bail!("This is not a PlayStation 2 memory card.") }
        let clusters = data.u32(48)? as usize;
        let page = [PAGE + SPARE, PAGE].into_iter().find(|page| clusters * 2 * page == data.len());
        let (Some(page), 512, 2) = (page, data.u16(40)?, data.u16(42)?) else { bail!("This memory card has a size the editor does not know.") };
        let first = data.u32(52)? as usize;
        Ok(Self { data, page, first })
    }

    pub fn into_data(self) -> Vec<u8> { self.data }

    fn cluster(&self, number: usize) -> Result<Vec<u8>> {
        let page = |number: usize| self.data.get(number * self.page..number * self.page + PAGE).ok_or_else(|| Error::new("The memory card is damaged."));
        Ok([page(number * 2)?, page(number * 2 + 1)?].concat())
    }

    /// The clusters of a file, in their order.
    fn chain(&self, start: usize) -> Result<Vec<usize>> {
        let (mut found, mut at) = (Vec::new(), start as u32);
        while at != LAST && at != u32::MAX {
            if found.len() > self.data.len() / CLUSTER { bail!("The memory card is damaged.") }
            found.push(at as usize);
            let table = self.data.u32(80 + at as usize / (256 * 256) * 4)?;
            let list = self.cluster(table as usize)?.u32(at as usize / 256 % 256 * 4)?;
            let next = self.cluster(list as usize)?.u32(at as usize % 256 * 4)?;
            if next & LINKED == 0 || next == u32::MAX { break }
            at = next & !LINKED;
        }
        Ok(found)
    }

    pub fn read(&self, file: &File) -> Result<Vec<u8>> {
        let mut data = Vec::new();
        for cluster in self.chain(file.start)? { data.extend(self.cluster(self.first + cluster)?) }
        data.truncate(file.size);
        if data.len() != file.size { bail!("{} is cut on the memory card.", file.name) }
        Ok(data)
    }

    fn list(&self, start: usize, count: usize) -> Result<Vec<File>> {
        let entries = self.read(&File { name: "The folder".into(), size: count * ENTRY, folder: true, start })?;
        entries.chunks(ENTRY).map(|entry| {
            let (mode, name) = (entry.u16(0)?, &entry[64..96]);
            let name = String::from_utf8_lossy(&name[..name.iter().position(|byte| *byte == 0).unwrap_or(32)]).into_owned();
            Ok((mode & EXISTS != 0 && name != "." && name != "..").then_some(File { name, size: entry.u32(4)? as usize, folder: mode & FOLDER != 0, start: entry.u32(16)? as usize }))
        }).filter_map(Result::transpose).collect()
    }

    /// The files of the first folder that has one with this name.
    pub fn folder_with(&self, name: &str) -> Result<Option<Vec<File>>> {
        let root = self.data.u32(60)? as usize;
        let count = self.cluster(self.first + root)?.u32(4)? as usize;
        for folder in self.list(root, count)?.iter().filter(|entry| entry.folder) {
            let files = self.list(folder.start, folder.size)?;
            if files.iter().any(|file| file.name == name) { return Ok(Some(files)) }
        }
        Ok(None)
    }

    /// The new content of a file, as long as the old one.
    pub fn write(&mut self, file: &File, data: &[u8]) -> Result<()> {
        if data.len() != file.size { bail!("{} must keep its size.", file.name) }
        for (cluster, part) in self.chain(file.start)?.into_iter().zip(data.chunks(CLUSTER)) {
            for (page, part) in part.chunks(PAGE).enumerate() {
                let at = ((self.first + cluster) * 2 + page) * self.page;
                self.data.set(at, part)?;
                if self.page > PAGE {
                    let sums: Vec<u8> = self.data[at..at + PAGE].chunks(128).flat_map(correction).collect();
                    self.data[at + PAGE..at + PAGE + CORRECTION].copy_from_slice(&sums);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// An empty card with one folder and its files, as the console writes it.
    pub fn synthetic(files: &[(&str, &[u8])]) -> Vec<u8> {
        const CLUSTERS: usize = 256;
        let mut pages = vec![0u8; CLUSTERS * CLUSTER];
        pages[..MAGIC.len()].copy_from_slice(MAGIC);
        // Cluster 1 says where the table is, cluster 2 is the table, the files start at 3.
        for (at, value) in [(40, 0x0002_0200), (48, CLUSTERS as u32), (52, 3), (60, 0), (80, 1)] { pages.put32(at, value.into()).unwrap() }
        pages.put32(CLUSTER, 2).unwrap();
        let (mut free, table) = (0usize, 2 * CLUSTER);
        let mut add = |pages: &mut Vec<u8>, data: &[u8]| -> usize {
            let start = free;
            for (index, part) in data.chunks(CLUSTER).enumerate() {
                let last = (index + 1) * CLUSTER >= data.len();
                pages.put32(table + free * 4, if last { u32::MAX.into() } else { i64::from(LINKED) + free as i64 + 1 }).unwrap();
                pages[(3 + free) * CLUSTER..][..part.len()].copy_from_slice(part);
                free += 1;
            }
            start
        };
        let entry = |mode: u16, size: usize, start: usize, name: &str| {
            let mut entry = vec![0u8; ENTRY];
            entry.put16(0, mode.into()).unwrap();
            entry.put32(4, size as i64).unwrap();
            entry.put32(16, start as i64).unwrap();
            entry[64..64 + name.len()].copy_from_slice(name.as_bytes());
            entry
        };
        add(&mut pages, &vec![0; 3 * ENTRY]);
        let places: Vec<usize> = files.iter().map(|(_, data)| add(&mut pages, data)).collect();
        let folder: Vec<u8> = files.iter().zip(places).flat_map(|((name, data), start)| entry(0x8497, data.len(), start, name)).collect();
        let start = add(&mut pages, &folder);
        let root = [entry(0x8427, 3, 0, "."), entry(0xA426, 0, 0, ".."), entry(0x8427, files.len(), start, "GAME")].concat();
        pages[3 * CLUSTER..][..root.len()].copy_from_slice(&root);
        pages.chunks(PAGE).flat_map(|page| [page.to_vec(), page.chunks(128).flat_map(correction).collect(), vec![0; 4]].concat()).collect()
    }

    #[test]
    fn a_file_is_written_with_its_correction() {
        // The page of a card that holds nothing else.
        assert_eq!((correction(&[0xFF; 128]), correction(&[0; 128])), ([0x77, 0x7F, 0x7F], [0x77, 0x7F, 0x7F]));
        let long: Vec<u8> = (0..2104u32).map(|at| at as u8).collect();
        let before = synthetic(&[("ONE", b"first"), ("TWO", &long)]);
        let mut card = Card::open(before.clone()).unwrap();
        let files = card.folder_with("TWO").unwrap().unwrap();
        assert_eq!((files.len(), card.read(&files[1]).unwrap()), (2, long.clone()));
        let mut edited = long;
        edited[2000] = 0x5A;
        card.write(&files[1], &edited).unwrap();
        assert!(card.write(&files[1], b"short").is_err());
        let after = card.into_data();
        let changed: Vec<usize> = (0..after.len()).filter(|at| after[*at] != before[*at]).map(|at| at / (PAGE + SPARE)).collect();
        assert!(!changed.is_empty() && changed.iter().all(|page| *page == changed[0]), "only one page changed");
        assert_eq!(Card::open(after).unwrap().read(&files[1]).unwrap(), edited);
        assert!(Card::open(vec![0; 1024]).is_err());
    }
}
