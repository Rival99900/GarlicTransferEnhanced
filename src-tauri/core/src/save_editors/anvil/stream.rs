//! The save files of the Assassin's Creed games, decrypted (PS4 and PS5).
//!
//! A game is a version, "acdbfe00", then containers cut in blocks. A block is
//! packed with LZO2A (PS4) or Kraken (PS5), or stored as it is. Three kinds of
//! checksum were found, one for each age of the engine, and each file is
//! checked with the one that fits before anything is written.
//!
//! The layout was read in real saves with the notes of TpRedNinja/ACSaveLib,
//! weicongx/acbf-resynced-savetools and comradesean/ACBrotherhoodEditor.
use super::super::common::Raw;
use crate::bail;
use crate::error::{Error, Result};

const MAGIC: [u8; 4] = [0xac, 0xdb, 0xfe, 0x00];
const SIGNATURE: [u8; 8] = [0x33, 0xaa, 0xfb, 0x57, 0x99, 0xfa, 0x04, 0x10];
const HEADER: usize = 15;
const BIGGEST: usize = 128 << 20;
/// Kraken, and Mermaid in Immortals Fenyx Rising.
const OODLE: [u8; 2] = [5, 9];

// ---- Checksums ----

/// A reflected checksum of 32 bits, with the start and the end each game gives it.
fn crc(data: &[u8], polynomial: u32, start: u32, end: u32) -> u32 {
    let mut table = [0u32; 256];
    for (index, value) in table.iter_mut().enumerate() {
        *value = (0..8).fold(index as u32, |value, _| if value & 1 == 1 { value >> 1 ^ polynomial } else { value >> 1 });
    }
    data.iter().fold(start, |sum, byte| table[((sum ^ u32::from(*byte)) & 255) as usize] ^ sum >> 8) ^ end
}

/// The first games, Rogue, Shadows and Black Flag Resynced.
fn first_sum(data: &[u8]) -> u32 {
    crc(data, 0xedb8_8320, 0x0b3c_475d, 0xffff_ffff)
}

/// From Syndicate to Mirage.
fn second_sum(data: &[u8]) -> u32 {
    crc(data, 0x82f6_3b78, 0xf798_6af2, 0x035b_d250)
}

/// Adler-32, but it starts from zero.
fn block_sum(data: &[u8]) -> u32 {
    let (mut low, mut high) = (0u32, 0u32);
    for part in data.chunks(5552) {
        for byte in part {
            low += u32::from(*byte);
            high += low;
        }
        low %= 65521;
        high %= 65521;
    }
    high << 16 | low
}

// ---- LZO2A ----

/// Bits are read low first, from a byte taken where the first of them is needed.
struct Bits<'a> { data: &'a [u8], at: usize, held: u32, count: u32 }

impl Bits<'_> {
    fn byte(&mut self) -> Result<usize> {
        self.at += 1;
        self.data.get(self.at - 1).map(|byte| usize::from(*byte)).ok_or_else(broken)
    }
    fn take(&mut self, count: u32) -> Result<usize> {
        if self.count < count {
            self.held |= (self.byte()? as u32) << self.count;
            self.count += 8;
        }
        let value = self.held & ((1 << count) - 1);
        self.held >>= count;
        self.count -= count;
        Ok(value as usize)
    }
}

fn broken() -> Error {
    Error::new("This save is damaged: one of its blocks cannot be opened.")
}

fn unpack(data: &[u8], size: usize) -> Result<Vec<u8>> {
    let mut bits = Bits { data, at: 0, held: 0, count: 0 };
    let mut out = Vec::with_capacity(size);
    loop {
        if bits.take(1)? == 0 {
            out.push(bits.byte()? as u8);
            continue;
        }
        let (length, back) = if bits.take(1)? == 0 {
            (bits.take(2)? + 2, bits.byte()? + 1)
        } else {
            let (low, high) = (bits.byte()?, bits.byte()?);
            let (mut length, back) = (low >> 5, low & 31 | high << 5);
            if length == 0 {
                length = 9;
                loop {
                    let more = bits.byte()?;
                    length += if more == 0 { 255 } else { more };
                    if more != 0 || length > size { break; }
                }
            } else {
                length += 2;
            }
            if back == 0 { break; }
            (length, back)
        };
        if back > out.len() || out.len() + length > size { return Err(broken()); }
        for _ in 0..length { out.push(out[out.len() - back]); }
    }
    if out.len() != size { return Err(broken()); }
    Ok(out)
}

struct Writer { out: Vec<u8>, flags: usize, count: u32 }

impl Writer {
    fn bits(&mut self, value: usize, count: u32) {
        for index in 0..count {
            if self.count == 0 {
                self.flags = self.out.len();
                self.out.push(0);
            }
            self.out[self.flags] |= ((value >> index & 1) as u8) << self.count;
            self.count = (self.count + 1) % 8;
        }
    }
}

fn pack(data: &[u8]) -> Vec<u8> {
    const WINDOW: usize = 8191;
    const TRIES: usize = 256;
    let hash = |at: usize| (u32::from(data[at]) | u32::from(data[at + 1]) << 8 | u32::from(data[at + 2]) << 16).wrapping_mul(0x9e37_79b1) as usize >> 17;
    let (mut heads, mut links) = (vec![usize::MAX; 1 << 15], vec![usize::MAX; data.len()]);
    let mut writer = Writer { out: Vec::with_capacity(data.len() / 4), flags: 0, count: 0 };
    let mut at = 0;
    while at < data.len() {
        let (mut length, mut back) = (0, 0);
        if at + 3 <= data.len() {
            let mut from = heads[hash(at)];
            for _ in 0..TRIES {
                if from == usize::MAX || at - from > WINDOW { break; }
                if data.get(at + length) == data.get(from + length) {
                    let same = data[at..].iter().zip(&data[from..]).take_while(|(one, other)| one == other).count();
                    if same > length { (length, back) = (same, at - from); }
                }
                from = links[from];
            }
        }
        // Three bytes far away take more room than three bytes.
        let step = if length < 3 { 1 } else { length };
        if step == 1 {
            writer.bits(0, 1);
            writer.out.push(data[at]);
        } else if length <= 5 && back <= 256 {
            writer.bits(1, 2);
            writer.bits(length - 2, 2);
            writer.out.push((back - 1) as u8);
        } else {
            writer.bits(3, 2);
            let short = if length <= 9 { length - 2 } else { 0 };
            writer.out.extend([(short << 5 | back & 31) as u8, (back >> 5) as u8]);
            if short == 0 {
                let rest = length - 10;
                writer.out.extend(std::iter::repeat_n(0, rest / 255));
                writer.out.push((rest % 255 + 1) as u8);
            }
        }
        let end = (at + step).min(data.len().saturating_sub(2)).max(at);
        for (place, link) in links[..end].iter_mut().enumerate().skip(at) {
            *link = std::mem::replace(&mut heads[hash(place)], place);
        }
        at += step;
    }
    writer.bits(3, 2);
    writer.out.extend([0x20, 0]);
    writer.out
}

// ---- Containers ----

pub struct Container { start: usize, end: usize, version: u16, codec: u8, block: usize, raw: usize }

fn container(data: &[u8], start: usize) -> Result<Container> {
    let (version, codec, block) = (data.u16(start + 8)?, data.byte(start + 10)?, data.u32(start + 11)? as usize);
    let whole = data.u32(start - 4)? as usize;
    if whole > BIGGEST { return Err(broken()); }
    let (mut at, mut raw) = (start + HEADER, 0);
    while raw < whole {
        let packed = data.byte(at)? == 1;
        let size = data.u32(at + 1)? as usize;
        raw += if packed { data.u32(at + 5)? as usize } else { size };
        at += if packed { 13 } else { 5 } + size;
    }
    if raw != whole || at > data.len() { return Err(broken()); }
    Ok(Container { start, end: at, version, codec, block, raw })
}

impl Container {
    pub fn open(&self, data: &[u8]) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(self.raw);
        let (mut at, mut kraken) = (self.start + HEADER, None);
        while at < self.end {
            let (packed, size) = (data.byte(at)? == 1, data.u32(at + 1)? as usize);
            if !packed {
                out.extend(data.get(at + 5..at + 5 + size).ok_or_else(broken)?);
                at += 5 + size;
                continue;
            }
            let (raw, sum) = (data.u32(at + 5)? as usize, data.u32(at + 9)?);
            let part = data.get(at + 13..at + 13 + size).ok_or_else(broken)?;
            if block_sum(part) != sum || raw > self.block { return Err(broken()); }
            if OODLE.contains(&self.codec) {
                let from = out.len();
                out.resize(from + raw, 0);
                let reader = kraken.get_or_insert_with(oozextract::Extractor::new);
                if reader.read_from_slice(part, &mut out[from..]).ok() != Some(raw) { return Err(broken()); }
            } else {
                out.extend(unpack(part, raw)?);
            }
            at += 13 + size;
        }
        Ok(out)
    }

    /// The blocks of the container, packed.
    fn blocks<'a>(&self, data: &'a [u8]) -> Result<Vec<&'a [u8]>> {
        let (mut at, mut found) = (self.start + HEADER, Vec::new());
        while at < self.end {
            let end = at + if data.byte(at)? == 1 { 13 } else { 5 } + data.u32(at + 1)? as usize;
            found.push(data.get(at..end).ok_or_else(broken)?);
            at = end;
        }
        Ok(found)
    }

    /// The same container with other bytes. A block that did not change stays
    /// packed as the game left it. The others are packed too, as the game does: stored as
    /// they are, a save became twice as big, more than its room on the PS5, and Shadows
    /// called it corrupted. Only a block that packing makes longer is stored.
    fn close(&self, raw: &[u8], old: &[(&[u8], &[u8])]) -> Vec<u8> {
        let mut out = SIGNATURE.to_vec();
        out.extend(self.version.to_le_bytes());
        out.push(self.codec);
        out.extend((self.block as u32).to_le_bytes());
        for (index, part) in raw.chunks(self.block).enumerate() {
            if let Some((_, block)) = old.get(index).filter(|(before, _)| *before == part) {
                out.extend(*block);
                continue;
            }
            // An Oodle block says itself that it is Kraken: a game that writes Mermaid reads it too.
            let packed = if OODLE.contains(&self.codec) { crate::kraken::pack(part) } else { pack(part) };
            if OODLE.contains(&self.codec) && packed.len() >= part.len() {
                out.push(0);
                out.extend((part.len() as u32).to_le_bytes());
                out.extend(part);
                continue;
            }
            out.push(1);
            for number in [packed.len() as u32, part.len() as u32, block_sum(&packed)] { out.extend(number.to_le_bytes()); }
            out.extend(packed);
        }
        out
    }
}

/// Where the checksum of a game is, from its version.
#[derive(Clone, Copy)]
enum Sum { Before, After(fn(&[u8]) -> u32), Head }

/// One game in a file: some files hold several, each with its own room.
pub struct Game { version: usize, end: usize, room: usize, room_start: usize, sum: Sum, sized: bool, pub containers: Vec<Container> }

fn containers(data: &[u8], from: usize, to: usize) -> Result<Vec<Container>> {
    let (mut found, mut at) = (Vec::new(), from);
    while let Some(next) = super::super::common::find(&data[..to], &SIGNATURE, at) {
        // The containers of a game follow each other; what is left of an older save does not.
        if next - at > 40 { break; }
        let one = container(data, next)?;
        at = one.end;
        found.push(one);
    }
    Ok(found)
}

impl Game {
    fn sum_of(&self, data: &[u8]) -> Option<(usize, u32)> {
        match self.sum {
            Sum::Before => Some((self.version - 4, first_sum(&data[self.version..self.end]))),
            Sum::After(sum) => Some((self.end - 4, sum(&data[self.version..self.end - 4]))),
            Sum::Head => Some((16, first_sum(&data[20..self.end]))),
        }
    }

    /// Where the game starts: its version, or the magic before it.
    pub fn start(&self) -> usize { self.version }

    /// Which room of the file it has.
    pub fn room_number(&self) -> usize {
        if self.room == usize::MAX { 0 } else { self.version / (self.room - self.room_start) }
    }

    fn checked(&self, data: &[u8]) -> bool {
        self.sum_of(data).is_some_and(|(at, sum)| data.u32(at) == Ok(sum))
    }
}

/// The games of a file.
pub fn games(data: &[u8]) -> Result<Vec<Game>> {
    let unknown = || Error::new("This save is not in a known format: choose the decrypted save of the game.");
    // Shadows and Black Flag Resynced start with the magic.
    if data.get(..4) == Some(&MAGIC) && data.u32(4)? >= 50 {
        let game = Game { version: 0, end: data.len(), room: usize::MAX, room_start: 0, sum: Sum::Head, sized: false, containers: containers(data, 20, data.len())? };
        return if game.checked(data) { Ok(vec![game]) } else { Err(damaged()) };
    }
    // A memory card holds rooms of the same size for the games, and one for the options.
    let rooms: Vec<(usize, usize)> = match data.len() {
        972_800 => vec![(0, 307_200), (307_200, 307_200), (614_400, 307_200)],
        1_894_400 => vec![(0, 921_600), (921_600, 921_600)],
        358_424 => vec![(51_200, 307_200)],
        _ => {
            let version = if data.get(8..12) == Some(&MAGIC) { 4 } else if data.get(4..8) == Some(&MAGIC) { 0 } else { return Err(unknown()) };
            let found = containers(data, version, data.len())?;
            let sum = if version == 4 { Sum::Before } else { Sum::After(second_sum) };
            let game = Game { version, end: data.len(), room: usize::MAX, room_start: 0, sum, sized: false, containers: found };
            return if game.checked(data) { Ok(vec![game]) } else { Err(damaged()) };
        }
    };
    let mut found = Vec::new();
    for (start, room) in rooms {
        let sized = data.get(start + 8..start + 12) == Some(&MAGIC);
        if !sized && data.get(start + 4..start + 8) != Some(&MAGIC) { continue; }
        let version = if sized { start + 4 } else { start };
        let containers = containers(data, version, start + room)?;
        let last = containers.last().ok_or_else(broken)?.end;
        let end = if sized { version + data.u32(start)? as usize } else { last + 4 };
        if end < last || end > start + room { return Err(broken()); }
        let mut game = Game { version, end, room: start + room, room_start: start, sum: Sum::After(second_sum), sized, containers };
        if !game.checked(data) { game.sum = Sum::After(first_sum); }
        if !game.checked(data) { return Err(damaged()); }
        found.push(game);
    }
    if found.is_empty() { bail!("This save has no game yet: save once in the game first."); }
    Ok(found)
}

fn damaged() -> Error {
    Error::new("This save does not pass the check of the game: it was damaged, or changed by another tool. Nothing can be edited safely.")
}

/// The file with some containers of a game changed: (container, its new bytes).
pub fn rebuilt(data: &[u8], game: &Game, changed: &[(usize, Vec<u8>)]) -> Result<Vec<u8>> {
    let mut out = data[..game.version].to_vec();
    let mut at = game.version;
    for (index, raw) in changed {
        let old = &game.containers[*index];
        out.extend(&data[at..old.start]);
        let before = old.open(data)?;
        let blocks = old.blocks(data)?;
        // Only when every block is as long as the game makes them.
        let kept: Vec<(&[u8], &[u8])> = if blocks.len() == before.len().div_ceil(old.block) { before.chunks(old.block).zip(blocks).collect() } else { Vec::new() };
        let new = old.close(raw, &kept);
        // Before a container: the size of what follows, sometimes two words, and its size once open.
        let (start, size) = (out.len(), old.end - old.start);
        let place = [8, 16].into_iter().find(|back| data.u32(old.start - back) == Ok((size + back - 4) as u32)).ok_or_else(broken)?;
        out.set(start - place, &((new.len() + place - 4) as u32).to_le_bytes())?;
        out.set(start - 4, &(raw.len() as u32).to_le_bytes())?;
        out.extend(new);
        at = old.end;
    }
    out.extend(&data[at..game.end]);
    let end = out.len();
    if game.room == usize::MAX {
        out.extend(&data[game.end..]);
    } else {
        if end > game.room { bail!("The changed save is too big for its slot: make fewer changes at once."); }
        out.extend(&data[end..]);
    }
    if game.sized { out.set(game.version - 4, &((end - game.version) as u32).to_le_bytes())?; }
    let new = Game { version: game.version, end, room: game.room, room_start: game.room_start, sum: game.sum, sized: game.sized, containers: Vec::new() };
    if let Some((place, sum)) = new.sum_of(&out) { out.set(place, &sum.to_le_bytes())?; }
    Ok(out)
}

/// The first game of the Ezio Collection is not cut in containers.
pub fn plain(data: &[u8], game: &Game) -> bool {
    game.containers.is_empty() && data.u32(game.version) == Ok(17)
}

/// A file that is not cut in containers, changed: only its checksum is left.
pub fn resealed(mut data: Vec<u8>) -> Result<Vec<u8>> {
    let sum = first_sum(&data[4..]);
    data.set(0, &sum.to_le_bytes())?;
    Ok(data)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn a_block_is_packed_and_unpacked() {
        let mut data: Vec<u8> = (0..40_000u32).map(|index| if index % 7 < 5 { (index / 300) as u8 } else { (index.wrapping_mul(2_654_435_761) >> 24) as u8 }).collect();
        data.extend([0; 3000]);
        for size in [0, 1, 2, 3, 10, 260, 270, 32_768, data.len()] {
            let part = &data[data.len() - size..];
            assert_eq!(unpack(&pack(part), size).unwrap(), part, "{size}");
        }
        assert!(pack(&[0; 32_768]).len() < 200);
        assert!(unpack(&pack(&data)[..100], data.len()).is_err());
    }

    /// A game made here, the way a file of the first games is.
    pub fn file(containers: &[Vec<u8>], version: u32) -> Vec<u8> {
        let mut data = if version < 40 { vec![0; 4] } else { Vec::new() };
        if version > 52 {
            data.extend(MAGIC);
            data.extend(version.to_le_bytes());
            data.extend([0; 20]);
        } else {
            data.extend(version.to_le_bytes());
            data.extend(MAGIC);
        }
        for raw in containers {
            let one = Container { start: 0, end: 0, version: 1, codec: if version < 50 { 2 } else { 5 }, block: 32_768, raw: raw.len() }.close(raw, &[]);
            data.extend((one.len() as u32 + 4).to_le_bytes());
            data.extend((raw.len() as u32).to_le_bytes());
            data.extend(one);
        }
        if version < 40 {
            let sum = first_sum(&data[4..]);
            data.set(0, &sum.to_le_bytes()).unwrap();
        } else if version > 52 {
            let sum = first_sum(&data[20..]);
            data.set(16, &sum.to_le_bytes()).unwrap();
        } else {
            let sum = second_sum(&data);
            data.extend(sum.to_le_bytes());
        }
        data
    }

    #[test]
    fn a_file_is_rebuilt_with_its_sums() {
        for version in [35, 49, 54] {
            let data = file(&[vec![1; 50], vec![2; 70_000]], version);
            let found = games(&data).unwrap();
            let new = rebuilt(&data, &found[0], &[(1, vec![3; 90_000])]).unwrap();
            let again = games(&new).unwrap();
            assert_eq!((again[0].containers[0].open(&new).unwrap(), again[0].containers[1].open(&new).unwrap()), (vec![1; 50], vec![3; 90_000]));
            // Packed like the game does, never bigger than it has to be.
            assert!(new.len() < 3_000, "{version}: {}", new.len());
            let mut bad = new.clone();
            bad[60] ^= 1;
            assert!(games(&bad).is_err());
        }
    }
}
