//! Need for Speed Rivals (file DATA of the save): a text with every statistic of
//! the game, encrypted with Blowfish, then a CRC-32 of what is encrypted.
//!
//! The key and the CRC come from save-decrypters by bucanero (GPL-3.0), written
//! for the PS3; the PS4 adds 16 bytes in front. What the names mean was read in a
//! real save. Lines are changed in place: the rest of the text stays as it is.
use super::*;
use aes::cipher::{generic_array::GenericArray, BlockDecrypt, BlockEncrypt, KeyInit};
use blowfish::Blowfish;

const KEY: [u8; 16] = [0x23, 0x91, 0xF2, 0x01, 0xB3, 0x6C, 0x85, 0xE8, 0x1B, 0x12, 0x72, 0xD6, 0x90, 0xFF, 0xA5, 0x45];
const HEADER: usize = 16;
const TEXT: usize = 20;
const CARS: &str = "VehicleStatisticsData";
const OWNED: &str = "3";
/// Every car of the complete save the editor was written with, police cars first.
const POLICE: [u32; 41] = [140484338, 244752306, 335705672, 464571890, 535643368, 631759442, 668853256, 767317810, 790668178, 935300936, 1013080830, 1413931218, 1547857064, 1599263208, 1614811912, 1710166984, 1799562665, 2391953330, 2445469362, 2542021298, 2604918767, 2777287112, 2795083250, 2879915908, 2897376530, 3016277064, 3061517384, 3127076222, 3153399090, 3265544882, 3411660360, 3412449906, 3573266248, 3622939144, 3778258706, 3778824626, 3842831176, 3884322802, 3946488242, 4196086738, 4223599282];
const RACER: [u32; 22] = [348784306, 494796594, 596845106, 696982098, 784470098, 1065920498, 1069457074, 1382169202, 1480252370, 1640879826, 1783933874, 1845718642, 1922204850, 2009683570, 2058581042, 2326073650, 2350548818, 2599777970, 2912720178, 3588353138, 3700615122, 4239365682];
/// The statistics of a car the player never drove.
const NEW_CAR: [(&str, &str, &str); 21] = [
    ("PerfMod_TopSpeed", "int", "0"), ("PerfMod_Acceleration", "int", "0"), ("PerfMod_Control", "int", "0"), ("PerfMod_Strength", "int", "0"), ("PerfMod_Toughness", "int", "0"), ("CarCustomization", "string", ""), ("WeaponIdTop", "int", "0"), ("WeaponIdRight", "int", "0"),
    ("TimeDriven", "float", "0.000000"), ("DistanceDriven", "float", "0.000000"), ("DriftDistance", "float", "0.000000"), ("TimeInAir", "float", "0.000000"), ("LongestAirTime", "float", "0.000000"), ("NumberOfEventsCompleted", "int", "0"), ("WeaponOwnershipData", "string", ""),
    ("LiveryOwnershipData0", "string", ""), ("LiveryOwnershipData1", "string", ""), ("LiveryOwnershipData2", "string", ""), ("LiveryOwnershipData3", "string", ""), ("LiveryOwnershipData4", "string", ""), ("_SyncNeed", "int", "0"),
];
const UPGRADES: [&str; 5] = ["PerfMod_TopSpeed", "PerfMod_Acceleration", "PerfMod_Control", "PerfMod_Strength", "PerfMod_Toughness"];
const UPGRADE: i64 = 5;
/// The highest level of a pursuit tech, and how many times it can be used.
const TECH: (i64, i64) = (3, 3);

/// (key, group of the save, name in the save, label, group on the page, highest, note)
type Number = (&'static str, &'static str, &'static str, &'static str, &'static str, i64, &'static str);
const NUMBERS: [Number; 12] = [
    ("RacerPoints", "RacerCredits", "RacerCredits", "Racer", "Speed Points", 999_999_999, "To buy cars, upgrades and pursuit tech."),
    ("CopPoints", "CopCredits", "CopCredits", "Cop", "Speed Points", 999_999_999, "To buy pursuit tech."),
    ("CopTakedowns", "WebPlayerStats", "CopTakedowns", "Cops wrecked", "Records", 999_999, ""),
    ("RacerTakedowns", "WebPlayerStats", "RacerTakedowns", "Racers wrecked", "Records", 999_999, ""),
    ("Busts", "PlayerStats", "TotalBustsMade", "Racers busted", "Records", 999_999, ""),
    ("BestBust", "WebPlayerStats", "BestBustScore", "Best bust", "Records", 9_999_999, ""),
    ("Heat", "WebPlayerStats", "HighestHeatLevel", "Highest heat level", "Records", 10, ""),
    ("CopRank", "WebPlayerStats", "CopRank", "Cop rank", "Records", 60, "The rank Autolog shows."),
    ("RacerRank", "WebPlayerStats", "RacerRank", "Racer rank", "Records", 60, "The rank Autolog shows."),
    ("Jumps", "PlayerStats", "JumpsCompleted", "Jumps done", "Records", 999, ""),
    ("Cameras", "PlayerStats", "SpeedCamerasTriggered", "Speed cameras flashed", "Records", 999, ""),
    ("Zones", "PlayerStats", "SpeedZonesComplete", "Speed zones done", "Records", 999, ""),
];

/// (what the names of the places start with, label)
const PLACES: [(&str, &str); 3] = [("RacerRoadRule", "Speed zones"), ("JumpSpot", "Jumps"), ("SpeedCamera", "Speed cameras")];

// ── The text ──

/// A group of statistics: what it is, its name, and the line of each value.
struct Group { kind: String, id: String, first: usize, stats: Vec<(String, usize)> }

pub(super) struct Save { data: Vec<u8>, lines: Vec<String>, groups: Vec<Group> }

fn crc(data: &[u8]) -> u32 {
    !data.iter().fold(0xEDCB_A987, |sum: u32, byte| (0..8).fold(sum ^ u32::from(*byte), |sum, _| if sum & 1 == 1 { sum >> 1 ^ 0xEDB8_8320 } else { sum >> 1 }))
}

fn cipher() -> Blowfish { <Blowfish>::new_from_slice(&KEY).expect("the key has the right length") }

/// What is between the quotes after a name: `"V": "12"`.
fn quoted<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    line.split_once(&format!("\"{name}\""))?.1.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?.split_once('"').map(|(value, _)| value)
}

impl Save {
    pub(super) fn open(data: Vec<u8>) -> Option<Self> {
        if data.len() < TEXT + 64 || data.u32(0).ok()? as usize != data.len() - HEADER { return None }
        let cipher = cipher();
        let mut text = String::new();
        'all: for block in data[TEXT..].as_chunks::<8>().0 {
            let mut block = *block;
            cipher.decrypt_block(GenericArray::from_mut_slice(&mut block));
            for byte in block {
                if byte == 0 { break 'all }
                text.push(byte.into());
            }
            if text.len() == 8 && !text.starts_with('{') { return None }
        }
        if !text.contains("\"T_SAVEFILEVERSION\"") { return None }
        let mut save = Self { data, lines: text.split('\n').map(str::to_owned).collect(), groups: Vec::new() };
        save.sort();
        Some(save)
    }

    fn sort(&mut self) {
        self.groups.clear();
        for (at, line) in self.lines.iter().enumerate() {
            if let Some(name) = quoted(line, "N") {
                if let Some(group) = self.groups.last_mut() { group.stats.push((name.into(), at)) }
            } else if let Some(id) = quoted(line, "E") {
                self.groups.push(Group { kind: String::new(), id: id.trim().into(), first: at, stats: Vec::new() });
            } else if let (Some(kind), Some(group)) = (quoted(line, "C"), self.groups.last_mut()) { group.kind = kind.into() }
        }
    }

    fn bytes(&self) -> Result<Vec<u8>> {
        let mut text: Vec<u8> = self.lines.join("\n").chars().map(|letter| letter as u8).collect();
        text.push(0);
        text.resize(text.len().next_multiple_of(8), 0);
        if TEXT + text.len() > self.data.len() { bail!("This save has no room left for these changes.") }
        let cipher = cipher();
        let mut data = self.data.clone();
        data[TEXT..].fill(0);
        for (at, block) in text.as_chunks::<8>().0.iter().enumerate() {
            let mut block = *block;
            cipher.encrypt_block(GenericArray::from_mut_slice(&mut block));
            data.set(TEXT + at * 8, &block)?;
        }
        let sum = crc(&data[TEXT..]);
        data.set(HEADER, &sum.to_be_bytes())?;
        Ok(data)
    }

    fn line(&self, group: &Group, name: &str) -> Option<usize> { group.stats.iter().find(|stat| stat.0 == name).map(|stat| stat.1) }

    fn of<'a>(&'a self, group: &Group, name: &str) -> &'a str { self.line(group, name).and_then(|line| quoted(&self.lines[line], "V")).unwrap_or("") }

    fn number(&self, group: &Group, name: &str) -> i64 { self.of(group, name).parse().unwrap_or(0) }

    fn group(&self, kind: &str) -> Option<&Group> { self.groups.iter().find(|group| group.kind == kind) }

    fn kind<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a Group> { self.groups.iter().filter(move |group| group.kind == kind) }

    fn put(&mut self, line: usize, value: &str) {
        let text = &self.lines[line];
        let Some((start, old)) = text.find("\"V\"").zip(quoted(text, "V")) else { return };
        let from = start + text[start + 3..].find('"').unwrap_or(0) + 4;
        self.lines[line] = format!("{}{value}{}", &text[..from], &text[from + old.len()..]);
    }

    /// (line, value) of the statistics that change, written together.
    fn put_all(&mut self, changes: Vec<(usize, String)>) -> usize {
        for (line, value) in &changes { self.put(*line, value) }
        changes.len()
    }
}

// ── The cars ──

/// Police cars have no livery of their own and no upgrade.
fn is_racer(save: &Save, car: &Group) -> bool {
    let id: u32 = car.id.parse().unwrap_or(0);
    RACER.contains(&id) || !POLICE.contains(&id) && !save.of(car, "LiveryOwnershipData0").is_empty()
}

fn owned(save: &Save, car: &Group) -> bool { save.of(car, "OwnershipLevel") == OWNED }

fn absent(save: &Save, racer: bool) -> Vec<u32> {
    let all: &[u32] = if racer { &RACER } else { &POLICE };
    all.iter().copied().filter(|id| !save.kind(CARS).any(|car| car.id == id.to_string())).collect()
}

/// The upgrades of the owned racer cars that are under the highest level.
fn low_upgrades(save: &Save) -> Vec<(usize, String)> {
    save.kind(CARS).filter(|car| owned(save, car) && is_racer(save, car)).flat_map(|car| UPGRADES.iter().filter(|name| save.number(car, name) < UPGRADE).filter_map(|name| save.line(car, name))).map(|line| (line, UPGRADE.to_string())).collect()
}

/// "1942370198_0_3," is a pursuit tech: which one, its level, its uses.
fn best_tech(list: &str) -> String {
    list.split(',').map(|tech| match tech.split('_').collect::<Vec<_>>()[..] {
        [id, level, uses] => format!("{id}_{}_{}", level.parse().unwrap_or(0).max(TECH.0), uses.parse().unwrap_or(0).max(TECH.1)),
        _ => tech.into(),
    }).collect::<Vec<_>>().join(",")
}

/// The pursuit tech of a side: the ones its cars already hold.
fn all_tech(save: &Save, racer: bool) -> Vec<String> {
    let mut found: Vec<String> = save.kind(CARS).filter(|car| is_racer(save, car) == racer).flat_map(|car| save.of(car, "WeaponOwnershipData").split(',')).filter_map(|tech| tech.split('_').next()).filter(|id| !id.is_empty()).map(str::to_owned).collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// The cars that hold a pursuit tech, once every one is at its best; `every` adds the others of that side.
fn low_tech(save: &Save, every: bool) -> Vec<(usize, String)> {
    let sides = [all_tech(save, false), all_tech(save, true)];
    save.kind(CARS).filter(|car| owned(save, car)).filter_map(|car| {
        let now = save.of(car, "WeaponOwnershipData");
        let wanted = if every {
            let ids = &sides[usize::from(is_racer(save, car))];
            ids.iter().map(|id| format!("{id}_{}_{},", TECH.0, TECH.1)).collect()
        } else { best_tech(now) };
        (!wanted.is_empty() && wanted != now).then(|| save.line(car, "WeaponOwnershipData").map(|line| (line, wanted)))?
    }).collect()
}

impl Save {
    fn own(&mut self, racer: bool) -> usize {
        let new = absent(self, racer);
        let lines: Vec<_> = self.kind(CARS).filter(|car| is_racer(self, car) == racer && !owned(self, car)).filter_map(|car| self.line(car, "OwnershipLevel")).map(|line| (line, OWNED.to_owned())).collect();
        let changed = self.put_all(lines) + new.len();
        // A new car goes before the first group: its line, minus the one that opens it.
        let Some(at) = self.groups.first().map(|group| group.first - 1) else { return changed };
        let stat = |name: &str, kind: &str, value: &str, end: &str| format!("    {{ \"N\":\"{name}\", \"A\":\"0\", \"T\":\"{kind}\", \"V\": \"{value}\" }}{end}");
        let cars: Vec<String> = new.iter().flat_map(|id| {
            let mut lines = vec!["  {".to_owned(), format!("   \"E\": \"{id}\","), format!("   \"C\": \"{CARS}\","), "   \"S\": [".to_owned(), stat("OwnershipLevel", "int", OWNED, ",")];
            lines.extend(NEW_CAR.iter().enumerate().map(|(index, (name, kind, value))| stat(name, kind, value, if index + 1 < NEW_CAR.len() { "," } else { "" })));
            lines.extend(["   ]".to_owned(), "  },".to_owned()]);
            lines
        }).collect();
        self.lines.splice(at..at, cars);
        self.sort();
        changed
    }
}

// ── Progress ──

/// The three lists of each chapter, one bit each.
fn lists(save: &Save, side: &str) -> Vec<(usize, String)> {
    let group = save.group(&format!("{side}Progression"));
    group.into_iter().flat_map(|group| (1..=20).map(move |chapter| (group, format!("{side}_Shotlist_{chapter}")))).filter(|(group, name)| save.number(group, name) & 7 != 7).filter_map(|(group, name)| save.line(group, &name)).map(|line| (line, "7".into())).collect()
}

fn places(save: &Save, prefix: &str) -> (usize, Vec<(usize, String)>) {
    let all: Vec<&Group> = save.kind("Collectables").filter(|place| place.id.starts_with(prefix)).collect();
    let left = all.iter().flat_map(|place| ["collected", "discovered"].map(|name| save.line(place, name))).flatten().filter(|line| quoted(&save.lines[*line], "V") != Some("1")).map(|line| (line, "1".into())).collect();
    (all.len(), left)
}

/// Gold is 0. Only the events that were done have a medal.
fn medals(save: &Save) -> (usize, Vec<(usize, String)>) {
    let all: Vec<usize> = save.groups.iter().filter_map(|group| save.line(group, "bestMedalIndex")).collect();
    let left = all.iter().filter(|line| quoted(&save.lines[**line], "V") != Some("0")).map(|line| (*line, "0".into())).collect();
    (all.len(), left)
}

// ── The page ──

fn plate(save: &Save) -> Option<(usize, String)> {
    let group = save.group("PlayerStats")?;
    Some((save.line(group, "LicensePlateText")?, save.of(group, "LicensePlateText").into()))
}

fn sheet(save: &Save) -> Value {
    let mut fields = Vec::new();
    for (key, kind, name, label, group, high, note) in NUMBERS {
        let Some(found) = save.group(kind).filter(|found| save.line(found, name).is_some()) else { continue };
        let value = save.number(found, name);
        let shown = labeled(field(key, value, group, 0, high.max(value)), label);
        fields.push(if note.is_empty() { shown } else { noted(shown, note) });
    }
    if let Some((_, text)) = plate(save) { fields.push(noted(labeled(field("Plate", text, "Licence plate", 0, 8), "Text"), "8 letters or digits at most.")) }
    let cars = |racer: bool| (save.kind(CARS).filter(|car| is_racer(save, car) == racer && owned(save, car)).count(), if racer { RACER.len() } else { POLICE.len() }.max(save.kind(CARS).filter(|car| is_racer(save, car) == racer).count()));
    let (mine, police) = (cars(true), cars(false));
    let garage = vec![
        noted(toggle("racer", "Every racer car", mine.0 >= mine.1), &format!("{} of {} are yours.", mine.0, mine.1)),
        noted(toggle("police", "Every police car", police.0 >= police.1), &format!("{} of {} are unlocked.", police.0, police.1)),
        noted(toggle("upgrades", "Every upgrade at level 5", low_upgrades(save).is_empty()), "Top speed, acceleration, control, strength and toughness of your racer cars."),
        noted(toggle("levels", "Your pursuit tech at its highest level", low_tech(save, false).is_empty()), "The EMP, the shockwave, the turbo and the others your cars already hold."),
        noted(toggle("tech", "Every pursuit tech on every car", low_tech(save, true).is_empty()), "Each side gets the ones you bought at least once."),
    ];
    let mut panels = vec![panel("garage", "Garage", garage, "The save only holds a number for each car, so the garage is changed as a whole.")];
    let (done, left) = (["Racer", "Cop"].map(|side| lists(save, side)), medals(save));
    let mut progress: Vec<Value> = [("Racer", "Every Speedlist of the racer"), ("Cop", "Every assignment of the cop")].iter().zip(&done).filter(|((side, _), _)| save.group(&format!("{side}Progression")).is_some())
        .map(|((side, label), left)| noted(toggle(side, label, left.is_empty()), &format!("{} of 20 chapters are complete.", 20 - left.len()))).collect();
    if left.0 > 0 { progress.push(noted(toggle("medals", "Gold on every event you did", left.1.is_empty()), &format!("{} events, {} without gold.", left.0, left.1.len()))) }
    if !progress.is_empty() { panels.push(panel("progress", "Career", progress, "")) }
    let map: Vec<Value> = PLACES.iter().map(|(prefix, label)| (prefix, label, places(save, prefix))).filter(|(.., (all, _))| *all > 0).map(|(prefix, label, (all, left))| noted(toggle(prefix, label, left.is_empty()), &format!("The {all} the save knows."))).collect();
    if !map.is_empty() { panels.push(panel("map", "Redview County", map, "")) }
    let mut presets = Vec::new();
    let points: serde_json::Map<String, Value> = fields.iter().filter(|field| field["group"] == "Speed Points" && field["value"].as_i64().is_some_and(|now| now < 99_999_999)).map(|field| (field["key"].string(), 99_999_999.into())).collect();
    if !points.is_empty() { presets.push(preset("points", "99,999,999 Speed Points", "soul", "For the racer and for the cop.", json!({ "fields": points }))) }
    presets.extend(tick_all("garage", "The whole garage, fully upgraded", "chest", "Every car, every upgrade and every pursuit tech.", &panels, &["garage"]));
    presets.extend(tick_all("map", "Everything on the map", "map", "Speed zones, jumps and speed cameras.", &panels, &["map"]));
    presets.extend(tick_all("career", "Trophies: the two careers", "trophy", "Every chapter of the racer and of the cop, with gold everywhere.", &panels, &["progress"]));
    json!({ "id": "0", "file": "DATA", "panelsName": "Garage and career", "name": "Racer and cop", "place": "One save", "slot": 1, "fields": fields, "inventory": [], "canAdd": [], "separateCopies": [], "panels": panels, "places": [], "groups": [], "presets": presets, "warnings": [],
        "about": [["Racer cars", format!("{} / {}", mine.0, mine.1)], ["Police cars", format!("{} / {}", police.0, police.1)]] })
}

fn read(path: &Path) -> Result<(PathBuf, Save)> {
    let found = search(path, |data| Save::open(data.to_vec()).is_some())?.ok_or_else(|| Error::new("This is not a save of Need for Speed Rivals, or it is still encrypted: choose the decrypted folder that holds DATA, INDEX and NAME."))?;
    Ok((found.0, Save::open(found.1).expect("this save was just read")))
}

pub fn inspect(path: &Path) -> Result { Ok(json!({ "editor": "nfs-rivals", "characters": [sheet(&read(path)?.1)] })) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut save) = read(path)?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        if key == "Plate" {
            let text = value.string().trim().to_uppercase();
            if text.len() > 8 || !text.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b' ') { bail!("The plate takes 8 letters or digits at most.") }
            if let Some((line, _)) = plate(&save) { save.put(line, &text); done.push(format!("Plate = {text}")) }
            continue;
        }
        let (_, kind, name, label, group, high, _) = NUMBERS.iter().find(|number| number.0 == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
        let Some((line, now)) = save.group(kind).and_then(|group| Some((save.line(group, name)?, save.number(group, name)))) else { continue };
        let value = clamp(value, 0, (*high).max(now), label)?;
        save.put(line, &value.to_string());
        done.push(if *group == "Speed Points" { format!("Speed Points of the {} = {value}", label.to_lowercase()) } else { format!("{label} = {value}") });
    }
    let asked = |panel: &str, key: &str| on(changes.key("panels").key(panel).key(key));
    // The cars first: the new ones get their upgrades too.
    for (racer, key, what) in [(true, "racer", "racer"), (false, "police", "police")] {
        if asked("garage", key) { done.push(format!("{} {what} cars added", save.own(racer))) }
    }
    if asked("garage", "upgrades") { let lines = low_upgrades(&save); done.push(format!("{} upgrades at level 5", save.put_all(lines))) }
    if asked("garage", "tech") { let lines = low_tech(&save, true); done.push(format!("Every pursuit tech on {} cars", save.put_all(lines))) }
    else if asked("garage", "levels") { let lines = low_tech(&save, false); done.push(format!("Pursuit tech at its highest level on {} cars", save.put_all(lines))) }
    for (side, label) in [("Racer", "Every Speedlist of the racer"), ("Cop", "Every assignment of the cop")] {
        if asked("progress", side) { let lines = lists(&save, side); save.put_all(lines); done.push(label.into()) }
    }
    if asked("progress", "medals") { let lines = medals(&save).1; done.push(format!("{} gold medals", save.put_all(lines))) }
    for (prefix, label) in PLACES {
        if asked("map", prefix) { let lines = places(&save, prefix).1; save.put_all(lines); done.push(label.into()) }
    }
    finish(&file, &save.bytes()?, |data| Save::open(data.to_vec()).filter(|again| again.lines == save.lines && data.at::<4>(HEADER).is_ok_and(|sum| sum == crc(&data[TEXT..]).to_be_bytes())).map(|_| ()).ok_or_else(|| Error::new("The text does not match.")), done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stat(name: &str, value: &str) -> String { format!("    {{ \"N\":\"{name}\", \"A\":\"0\", \"T\":\"int\", \"V\": \"{value}\" }}") }

    fn group(id: &str, kind: &str, stats: &[(&str, &str)]) -> String {
        format!("  {{\n   \"E\": \"{id}\",\n   \"C\": \"{kind}\",\n   \"S\": [\n{}\n   ]\n  }}", stats.iter().map(|(name, value)| stat(name, value)).collect::<Vec<_>>().join(",\n"))
    }

    fn made() -> Vec<u8> {
        let groups = [
            group("2912720178", CARS, &[("OwnershipLevel", "3"), ("PerfMod_TopSpeed", "2"), ("WeaponOwnershipData", "1080243171_1_2,"), ("LiveryOwnershipData0", "abc=")]),
            group("2897376530", CARS, &[("OwnershipLevel", "0"), ("PerfMod_TopSpeed", "0"), ("WeaponOwnershipData", ""), ("LiveryOwnershipData0", "")]),
            group("", "RacerCredits", &[("RacerCredits", "1200")]), group("", "PlayerStats", &[("LicensePlateText", "OLD")]), group("JumpSpot001  ", "Collectables", &[("collected", "0"), ("discovered", "1")]),
        ];
        let text = format!("{{\n \"T_SAVEFILEVERSION\":\"3\",\n \"T_USERSTATCONTAINERS\":[\n{}\n ]\n}}\n", groups.join(",\n"));
        let mut data = vec![0; 0x40000];
        data.put32(0, 0x40000 - HEADER as i64).unwrap();
        let mut save = Save { data, lines: text.split('\n').map(str::to_owned).collect(), groups: Vec::new() };
        save.sort();
        save.bytes().unwrap()
    }

    #[test]
    fn the_garage_the_points_and_the_map_change() {
        let folder = files::temporary_folder(&std::env::temp_dir(), "gte-rivals-").unwrap();
        let file = folder.join("DATA");
        std::fs::write(&file, made()).unwrap();
        std::fs::write(folder.join("NAME"), "SAVEFILE").unwrap();
        let before = &inspect(&folder).unwrap()["characters"][0];
        assert_eq!((before["fields"][0]["value"].clone(), before["fields"][1]["value"].text()), (1200.into(), "OLD"));
        apply(&folder, &json!({ "fields": { "RacerPoints": 5_000_000, "Plate": "gte 2026" }, "panels": { "garage": { "racer": 1, "police": 1, "upgrades": 1, "tech": 1 }, "map": { "JumpSpot": 1 } } })).unwrap();
        let save = read(&file).unwrap().1;
        assert_eq!((save.kind(CARS).count(), save.kind(CARS).all(|car| owned(&save, car))), (RACER.len() + POLICE.len(), true));
        assert_eq!((plate(&save).unwrap().1.as_str(), save.of(save.group("RacerCredits").unwrap(), "RacerCredits")), ("GTE 2026", "5000000"));
        let car = save.kind(CARS).find(|car| car.id == "2912720178").unwrap();
        assert_eq!((save.of(car, "PerfMod_TopSpeed"), save.of(car, "WeaponOwnershipData"), save.of(car, "LiveryOwnershipData0")), ("5", "1080243171_3_3,", "abc="));
        assert_eq!(save.of(save.group("Collectables").unwrap(), "collected"), "1");
        let text = save.lines.join("\n");
        assert!(serde_json::from_str::<Value>(&text).is_ok(), "the text is still JSON");
        assert!(apply(&file, &json!({ "fields": { "Plate": "TOO \"LONG\"" } })).is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
