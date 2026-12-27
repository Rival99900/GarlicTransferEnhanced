//! Need for Speed: Hot Pursuit Remastered (MUD64.8.NFS11Save): a small database,
//! not encrypted. GarlicTransfer Enhanced's own editor; its layout was read in a
//! real save, where every table gives the name and the place of its columns.
//!
//!   0x180  the tables, 0x250 bytes each: name (+4), size of a row (+0x14), its
//!          columns from +0x18 (name, type, place), then how many columns (+0x188)
//!          and where the first page is (+0x18C)
//!   pages  0x100 bytes: next page (+4), table (+0xC), bytes used (+0x14), rows
use super::*;

const START: &[u8] = &[0, 0, 4, 0, 2];
const TABLES: usize = 0x180;
const TABLE: usize = 0x250;
const COLUMN: usize = 16;
const PAGE: usize = 0x100;
const ROWS: usize = 0x1C;
/// One more bounty, and the last rank comes with everything it unlocks.
const NEARLY: i64 = 9_999_999;
const MOST_BOUNTY: i64 = 10_000_000;

/// (key, name in the table of the statistics, label, group, highest, note)
const NUMBERS: [(&str, &[u8; 4], &str, &str, i64, &str); 7] = [
    ("CopBounty", b"CPBT", "Cop", "Bounty", MOST_BOUNTY, "Rank 20 comes at 10,000,000. The game unlocks the cars of a rank when you reach it in an event."),
    ("RacerBounty", b"RCBT", "Racer", "Bounty", MOST_BOUNTY, "Rank 20 comes at 10,000,000. The game unlocks the cars of a rank when you reach it in an event."),
    ("CopBusts", b"CBST", "Racers busted", "Records", 999_999, ""), ("RacerEscapes", b"RESC", "Escapes as a racer", "Records", 999_999, ""), ("RacerBusted", b"RBST", "Times busted", "Records", 999_999, ""),
    ("CopTime", b"CPTM", "Time as a cop", "Records", LONGEST, ""), ("RacerTime", b"RCTM", "Time as a racer", "Records", LONGEST, ""),
];

/// Hue, saturation and brightness, from 0 to 1, as the paint shop keeps them.
const PAINTS: [(&str, [f32; 3]); 12] = [
    ("Black", [0.0, 0.0, 0.03]), ("White", [0.0, 0.0, 0.95]), ("Silver", [0.0, 0.0, 0.6]), ("Red", [0.0, 0.95, 0.8]), ("Orange", [0.07, 0.95, 0.9]), ("Yellow", [0.15, 0.93, 0.9]),
    ("Green", [0.34, 0.75, 0.6]), ("Turquoise", [0.5, 0.85, 0.75]), ("Blue", [0.6, 0.9, 0.8]), ("Purple", [0.76, 0.75, 0.7]), ("Pink", [0.88, 0.54, 0.9]), ("Gold", [0.12, 0.7, 0.7]),
];

fn is_save(data: &[u8]) -> bool { data.starts_with(START) && Table::find(data, "stat_i").is_ok() && Table::find(data, "custom_col").is_ok() }

struct Table { at: usize, row: usize }

impl Table {
    fn find(data: &[u8], name: &str) -> Result<Self> {
        for at in (TABLES..data.len()).step_by(TABLE).take(64) {
            let Some(title) = data.get(at + 4..at + 0x14) else { break };
            if title.split(|byte| *byte == 0).next() == Some(name.as_bytes()) { return Ok(Self { at, row: data.u16(at + 0x14)?.into() }) }
        }
        bail!("The table {name} was not found in this save.")
    }

    fn column(&self, data: &[u8], name: &str) -> Result<usize> {
        for index in 0..data.u32(self.at + 0x188)?.min(32) as usize {
            let at = self.at + 0x18 + index * COLUMN;
            if data.at::<13>(at)?.split(|byte| *byte == 0).next() == Some(name.as_bytes()) { return Ok(data.u16(at + 14)?.into()) }
        }
        bail!("The column {name} was not found in this save.")
    }

    /// Where each row starts.
    fn rows(&self, data: &[u8]) -> Result<Vec<usize>> {
        let (mut rows, mut page) = (Vec::new(), data.u32(self.at + 0x18C)? as usize);
        for _ in 0..data.len() / PAGE {
            if page == 0 { return Ok(rows) }
            if data.u32(page + 0xC)? as usize != self.at || self.row == 0 { break }
            let used = usize::from(data.u16(page + 0x14)?);
            if used > PAGE - ROWS { break }
            rows.extend((0..used / self.row).map(|index| page + ROWS + index * self.row));
            page = data.u32(page + 4)? as usize;
        }
        bail!("The tables of this save are damaged.")
    }
}

/// Where the value of a statistic is.
fn number(data: &[u8], name: &[u8; 4]) -> Result<Option<usize>> {
    let table = Table::find(data, "stat_i")?;
    let (id, value) = (table.column(data, "id")?, table.column(data, "value")?);
    for row in table.rows(data)? {
        if data.u32(row + id)? == u32::from_be_bytes(*name) { return Ok(Some(row + value)) }
    }
    Ok(None)
}

/// Where the paint of each car is: hue, saturation and brightness in a row.
fn paints(data: &[u8]) -> Result<Vec<[usize; 3]>> {
    let table = Table::find(data, "custom_col")?;
    let [hue, saturation, brightness] = ["hue", "saturation", "brightness"].map(|name| table.column(data, name));
    let places = [hue?, saturation?, brightness?];
    Ok(table.rows(data)?.into_iter().map(|row| places.map(|place| row + place)).collect())
}

fn painted(data: &[u8], places: &[usize; 3], paint: &[f32; 3]) -> bool { places.iter().zip(paint).all(|(at, value)| data.f32(*at).is_ok_and(|now| (now - value).abs() < 0.001)) }

fn sheet(data: &[u8], name: &str) -> Result<Value> {
    let mut fields = Vec::new();
    for (key, id, label, group, high, note) in NUMBERS {
        let Some(at) = number(data, id)? else { continue };
        let value = i64::from(data.i32(at)?);
        let shown = if high == LONGEST { time_field(key, value, group) } else { field(key, value, group, 0, high.max(value)) };
        let shown = labeled(shown, label);
        fields.push(if note.is_empty() { shown } else { noted(shown, note) });
    }
    let cars = paints(data)?;
    let now = PAINTS.iter().position(|(_, paint)| !cars.is_empty() && cars.iter().all(|car| painted(data, car, paint)));
    let names: Vec<&str> = std::iter::once("As they are").chain(PAINTS.iter().map(|paint| paint.0)).collect();
    let mut panels = Vec::new();
    if !cars.is_empty() { panels.push(panel("paint", "Paint shop", vec![choice("all", &format!("Paint of the {} cars", cars.len()), Some(now.map_or(0, |now| now + 1)), &names)], "The save only holds a number for each car, so they are all painted at once. You can still change one in the game.")) }
    let rows = |table: &str| Table::find(data, table).and_then(|table| table.rows(data)).map_or(0, |rows| rows.len());
    let mut presets = Vec::new();
    let low: serde_json::Map<String, Value> = fields.iter().filter(|field| field["group"] == "Bounty" && field["value"].as_i64().is_some_and(|now| now < NEARLY)).map(|field| (field["key"].string(), NEARLY.into())).collect();
    if !low.is_empty() { presets.push(preset("bounty", "Rank 20 at your next event", "level", "One point under the last rank: finish an event on each side, and the game unlocks every car and pursuit tech.", json!({ "fields": low }))) }
    Ok(json!({ "id": "0", "file": name, "name": "Racer and cop", "place": "One save", "slot": 1, "fields": fields, "inventory": [], "canAdd": [], "separateCopies": [], "panels": panels, "places": [], "groups": [], "presets": presets,
        "warnings": ["This save ends with 16 bytes that may be a signature of the game, and nobody knows how to write them. If the game refuses the edited save, put the backup back."],
        "about": [["Events done", rows("events").to_string()], ["Unlocks", rows("unlocks").to_string()], ["Cars", cars.len().to_string()]] }))
}

fn read(path: &Path) -> Result<(PathBuf, Vec<u8>)> { search(path, is_save)?.ok_or_else(|| Error::new("This is not a save of Need for Speed: Hot Pursuit Remastered: choose the decrypted folder that holds MUD64.8.NFS11Save.")) }

pub fn inspect(path: &Path) -> Result {
    let (file, data) = read(path)?;
    Ok(json!({ "editor": "nfs-hot-pursuit", "characters": [sheet(&data, &files::name_of(&file))?] }))
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut data) = read(path)?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        let (_, id, label, group, high, _) = NUMBERS.iter().find(|number| number.0 == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
        let Some(at) = number(&data, id)? else { continue };
        let value = clamp(value, 0, (*high).max(data.i32(at)?.into()), label)?;
        data.put32(at, value)?;
        done.push(if *group == "Bounty" { format!("Bounty of the {} = {value}", label.to_lowercase()) } else { format!("{label} = {value}") });
    }
    if let Some((name, paint)) = changes.key("panels").key("paint").key("all").as_u64().and_then(|index| (index as usize).checked_sub(1)).and_then(|index| PAINTS.get(index)) {
        let cars = paints(&data)?;
        for (at, value) in cars.iter().flat_map(|car| car.iter().zip(paint)) { data.set(*at, &value.to_le_bytes())? }
        done.push(format!("{} cars painted: {name}", cars.len()));
    }
    finish(&file, &data, |data| sheet(data, "").map(|_| ()), done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A save with the two tables the editor changes; the colours take two pages.
    fn made() -> Vec<u8> {
        let mut data = vec![0; 0x1000];
        data.set(0, START).unwrap();
        for (index, (name, row, columns, page)) in [("stat_i", 8, vec![("id", 0), ("value", 4)], 0x800), ("custom_col", 17, vec![("vehicle_id", 0), ("hue", 4), ("saturation", 8), ("brightness", 12), ("mat_index", 16)], 0x900)].into_iter().enumerate() {
            let at = TABLES + index * TABLE;
            data.set(at + 4, name.as_bytes()).unwrap();
            data.put16(at + 0x14, row).unwrap();
            for (index, (column, place)) in columns.iter().enumerate() {
                data.set(at + 0x18 + index * COLUMN, column.as_bytes()).unwrap();
                data.put16(at + 0x18 + index * COLUMN + 14, *place).unwrap();
            }
            data.put32(at + 0x188, columns.len() as i64).unwrap();
            data.put32(at + 0x18C, page).unwrap();
        }
        for (page, table, used, next) in [(0x800, TABLES, 16, 0), (0x900, TABLES + TABLE, 34, 0xA00), (0xA00, TABLES + TABLE, 17, 0)] {
            data.put32(page + 4, next).unwrap();
            data.put32(page + 0xC, table as i64).unwrap();
            data.put16(page + 0x14, used).unwrap();
        }
        for (row, id, value) in [(0, b"CPBT", 1500), (1, b"RCTM", 60)] {
            data.put32(0x800 + ROWS + row * 8, u32::from_be_bytes(*id).into()).unwrap();
            data.put32(0x800 + ROWS + row * 8 + 4, value).unwrap();
        }
        data
    }

    #[test]
    fn the_bounty_and_the_paint_change_and_the_rest_stays() {
        let folder = files::temporary_folder(&std::env::temp_dir(), "gte-hot-pursuit-").unwrap();
        let file = folder.join("MUD64.8.NFS11Save");
        let before = made();
        std::fs::write(&file, &before).unwrap();
        std::fs::write(folder.join("controls.NFS11Save"), "[General]").unwrap();
        let shown = &inspect(&folder).unwrap()["characters"][0];
        assert_eq!((shown["fields"][0]["value"].clone(), shown["fields"][1]["key"].text(), shown["about"][2][1].text()), (1500.into(), "RacerTime", "3"));
        apply(&folder, &json!({ "fields": { "CopBounty": NEARLY }, "panels": { "paint": { "all": 4 } } })).unwrap();
        let after = files::read(&file).unwrap();
        assert_eq!(i64::from(after.i32(0x800 + ROWS + 4).unwrap()), NEARLY);
        assert!(paints(&after).unwrap().iter().all(|car| painted(&after, car, &PAINTS[3].1)));
        assert_eq!((0..after.len()).filter(|at| before[*at] != after[*at]).filter(|at| !(0x800..0xB00).contains(at)).count(), 0);
        // A page that belongs to another table is a damaged save.
        let mut broken = before.clone();
        broken.put32(0xA00 + 0xC, 0).unwrap();
        std::fs::write(&file, &broken).unwrap();
        assert!(inspect(&folder).is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
