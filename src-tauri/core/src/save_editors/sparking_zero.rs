//! Dragon Ball: Sparking! ZERO (MainGameSaveData on PS5).
//!
//! GarlicTransfer Enhanced's own editor. Rival99900 found how the game hides its
//! save: a zstd frame, mixed with the numbers of an xorshift generator that the
//! MD5 of the data starts, the MD5 itself being spread in the file. Inside are
//! the properties of Unreal Engine, without a header. The names of the fighters,
//! the stages and the items come from the lists of the Dragon Ball Z League.
use super::common::*;
use super::gvas::{Data, Props, Save};
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use md5::{Digest, Md5};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const NAME: &str = "maingamesavedata";
const MARK: u8 = 2;
const TAG: usize = 16;
/// A frame bigger than this is not a save.
const BIGGEST: usize = 256 * 1024 * 1024;

const MONEY: i64 = 999_999_999;
const RICH: i64 = 99_999_999;
/// The mastery a save at its top has: (rank, points)
const MASTERY: (i64, i64) = (7, 10_000_000);
/// (name in the save, label, highest)
const NUMBERS: [(&str, &str, i64); 5] = [("Money", "Zeni", MONEY), ("RankPoint", "Player experience", MONEY), ("Rank", "Player level", 999), ("ZItemFrameMax", "Ability points of each fighter", 7), ("EmoteFrameMax", "Emotes of each fighter", 4)];
const FRAMES: [&str; 2] = ["ZItemFrameMax", "EmoteFrameMax"];
/// What can be locked: (list, label, where its names are)
const LISTS: [(&str, &str, &str); 15] = [
    ("CharacterDataList", "Fighters", "characters"), ("MapDataList", "Stages", "maps"), ("CharacterItemDataList", "Ability items, outfits and voices", "items"), ("ShopItemDataList", "Everything of the shop", ""),
    ("DramaticExtraDatas", "Bonus battles", ""), ("MovieItemDataList", "Films", ""), ("TextTitleItemDataList", "Titles", ""), ("IconTitleItemDataList", "Title icons", ""), ("PlayerCardBGItemDataList", "Player card backgrounds", ""),
    ("BattleBGMDataList", "Battle music", ""), ("BGMDataList", "Music", ""), ("EditPartsImageDataList", "Custom battle scenes", ""), ("EditPartsTextDataList", "Custom battle text sets", ""), ("DRMEditPictureDataList", "Custom battle pictures", ""), ("DRMEditBaseTextDataList", "Custom battle lines", ""),
];
const LOCKED: &str = "EKoratUnLockMode::Lock";
const NEW: &str = "EKoratUnLockMode::New";
const DRAGONS: [(&str, &str); 3] = [("EDragonType::SH000", "Shenron"), ("EDragonType::SH001", "Porunga"), ("EDragonType::SH002", "Super Shenron")];
const BALLS: usize = 7;
const MISSIONS: [(&str, &str); 3] = [("EMenuMissionMode::LifeLong", "Every mission of Whis, the Omni-King and the others"), ("EMenuMissionMode::Tutorial", "Every mission of the beginner"), ("EMenuMissionMode::Trophy", "Every mission that goes with a trophy")];
const UNDONE: &str = "ESSMissionCleraMode::NotClear";
const DONE: &str = "ESSMissionCleraMode::Reward";

pub fn is_save(name: &str) -> bool { name.eq_ignore_ascii_case(NAME) }

// ---- What hides the save ----

struct Mix([u32; 4]);

impl Mix {
    fn new(from: u32) -> Self {
        let mut last = from;
        Self(std::array::from_fn(|at| { last = (last ^ last >> 30).wrapping_mul(0x384B_5D41).wrapping_add(at as u32 + 1); last }))
    }

    fn next(&mut self) -> u32 {
        let [first, second, third, fourth] = self.0;
        let one = first ^ first << 11;
        let new = fourth ^ fourth >> 19 ^ one ^ one >> 8;
        self.0 = [second, third, fourth, new];
        new
    }

    fn over(mut self, data: &mut [u8]) {
        for part in data.chunks_mut(4) { for (byte, mix) in part.iter_mut().zip(self.next().to_le_bytes()) { *byte ^= mix } }
    }
}

fn start(sum: &[u8; TAG], from: u32) -> Mix {
    let word = |at: usize| u32::from_le_bytes([sum[at], sum[at + 1], sum[at + 2], sum[at + 3]]);
    Mix::new(from ^ word(0) ^ word(8))
}

fn open(data: &[u8]) -> Result<Vec<u8>> {
    let wrong = || Error::new("This is not a save of Dragon Ball: Sparking! ZERO.");
    // A save that is already in clear starts with its first property.
    if data.starts_with(b"\x09\0\0\0SlotName\0") { return Ok(data.to_vec()) }
    let size = data.len().checked_sub(TAG).filter(|size| *size > TAG).ok_or_else(wrong)?;
    let step = size / (TAG + 1);
    let mut plain = data[..size - TAG * step].to_vec();
    let mut sum = [0; TAG];
    for (at, part) in data[size - TAG * step..].chunks_exact(step + 1).enumerate() { sum[TAG - 1 - at] = part[0]; plain.extend(&part[1..]); }
    let from = Mix::new(0).next();
    Mix::new(from).over(&mut sum);
    start(&sum, from).over(&mut plain);
    if plain.len() != size || Md5::digest(&plain)[..] != sum || plain[0] != MARK { return Err(wrong()) }
    zstd::bulk::decompress(&plain[1..], BIGGEST).map_err(|_| wrong())
}

fn close(clear: &[u8]) -> Result<Vec<u8>> {
    const LEVEL: i32 = 9;
    let mut plain = vec![MARK];
    plain.extend(zstd::bulk::compress(clear, LEVEL).map_err(|_| Error::new("The save could not be compressed."))?);
    let mut sum: [u8; TAG] = Md5::digest(&plain).into();
    let from = Mix::new(0).next();
    start(&sum, from).over(&mut plain);
    Mix::new(from).over(&mut sum);
    let step = plain.len() / (TAG + 1);
    let (first, rest) = plain.split_at(plain.len() - TAG * step);
    let mut out = first.to_vec();
    for (at, part) in rest.chunks_exact(step).enumerate() { out.push(sum[TAG - 1 - at]); out.extend(part); }
    Ok(out)
}

// ---- What is inside ----

type Pairs = Vec<(Data, Data)>;

fn pairs<'a>(all: &'a Props, name: &str) -> &'a [(Data, Data)] { match all.get(name) { Some(Data::Map(pairs)) => pairs, _ => &[] } }
fn pairs_mut<'a>(all: &'a mut Props, name: &str) -> Option<&'a mut Pairs> { match all.get_mut(name) { Some(Data::Map(pairs)) => Some(pairs), _ => None } }

/// The key of a line: a text, or a struct that holds one.
fn key(data: &Data) -> &str { match data { Data::Props(props) => props.text("Key"), Data::Text(text) => &text.value, _ => "" } }
fn inside(data: &Data) -> Option<&Props> { match data { Data::Props(props) => Some(props), _ => None } }
fn inside_mut(data: &mut Data) -> Option<&mut Props> { match data { Data::Props(props) => Some(props), _ => None } }

fn is_locked(one: &Props) -> bool { one.text("UnLockMode") == LOCKED || one.text("UnlockInfo") == LOCKED }

fn unlock(one: &mut Props) {
    for name in ["UnLockMode", "UnlockInfo"] { if one.text(name) == LOCKED { one.set(name, Data::Text(NEW.into())); } }
    if let Some(detail) = one.props_mut("UnLockDetail") { if !detail.flag("bDLCUnLock") { detail.set("bGamePlayUnLock", Data::Bool(true)); } }
}

fn number(value: i64) -> Data { Data::Number(value.to_le_bytes().to_vec()) }

fn names(list: &str) -> &'static HashMap<String, String> {
    static ALL: OnceLock<BTreeMap<&'static str, HashMap<String, String>>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let data = table("sparking-zero");
        ["characters", "maps", "items"].into_iter().map(|list| (list, crate::js::list(&data.0[list]).iter().map(|one| (one[0].string(), one[1].string())).collect())).collect()
    });
    static NONE: OnceLock<HashMap<String, String>> = OnceLock::new();
    all.get(list).unwrap_or_else(|| NONE.get_or_init(HashMap::new))
}

/// How many missions of a list are left.
fn left(missions: &Props) -> usize { pairs(missions, "MissionUserData").iter().filter_map(|one| inside(&one.1)).filter(|one| one.text("ClearMode") == UNDONE).count() }

fn read(path: &Path) -> Result<(PathBuf, Props, Vec<u8>)> {
    let file = file_of(path, &is_save, "No MainGameSaveData here: choose the save of the game.")?;
    let (all, rest) = Save::inside(&open(&files::read(&file)?)?)?;
    if all.props("PlayerStatusData").is_none() { bail!("This is not a save of Dragon Ball: Sparking! ZERO.") }
    Ok((file, all, rest))
}

pub fn inspect(path: &Path) -> Result {
    let (file, all, _) = read(path)?;
    let file = files::name_of(&file);
    let empty = Props(Vec::new());
    let player = all.props("PlayerStatusData").unwrap_or(&empty);
    let mut sheet = Sheet { id: file.clone(), file, name: "Player".into(), place: format!("Level {}", player.number("Rank")), panels_name: "Unlocks and missions", ..Sheet::default() };
    for (name, label, high) in NUMBERS {
        if player.get(name).is_none() { continue }
        let now = player.number(name) as i64;
        sheet.fields.push(labeled(field(name, now, if FRAMES.contains(&name) { "Fighters" } else { "Player" }, 0, high.max(now)), label));
    }
    let locks: Vec<Value> = LISTS.iter().filter(|(list, ..)| !pairs(&all, list).is_empty()).map(|(list, label, names_at)| {
        let whole = pairs(&all, list);
        let locked: Vec<&str> = whole.iter().filter(|one| inside(&one.1).is_some_and(is_locked)).map(|one| key(&one.0)).collect();
        let known: Vec<&str> = locked.iter().filter_map(|id| names(names_at).get(*id)).map(String::as_str).take(4).collect();
        let some = if known.is_empty() { String::new() } else { format!(": {}{}", known.join(", "), if locked.len() > known.len() { "…" } else { "" }) };
        noted(toggle(list, label, locked.is_empty()), &format!("{} of {} open{}", whole.len() - locked.len(), whole.len(), some))
    }).collect();
    sheet.panels.push(panel("unlocks", "Unlocks", locks, "What belongs to an extra pack only shows with this pack on the console."));
    let stories = all.props("AdventureIFData").map(|story| pairs(story, "CharacterData")).unwrap_or_default();
    let story: Vec<Value> = stories.iter().filter_map(|(id, one)| {
        let (id, one) = (key(id), inside(one)?);
        let parts = pairs(one, "EventBlockDataMap");
        let open = parts.iter().filter(|part| inside(&part.1).is_some_and(|part| !is_locked(part))).count();
        Some(noted(toggle(id, names("characters").get(id).map_or(id, String::as_str), open == parts.len() && !is_locked(one)), &format!("{open} of {} chapters open", parts.len())))
    }).collect();
    if !story.is_empty() { sheet.panels.push(panel("story", "Episode Battle: every chapter and every other branch", story, "They can then be played in any order.")) }
    let mut fighters: Vec<(String, Value)> = pairs(&all, "CharacterRecord").iter().filter_map(|(id, one)| {
        let (id, one) = (key(id), inside(one)?);
        let name = names("characters").get(id).map_or(id, String::as_str);
        Some((name.to_string(), entry(id, name, one.number("ProficiencyRank") as i64, 0, MASTERY.0)))
    }).collect();
    fighters.sort_by(|one, other| one.0.cmp(&other.0));
    let low: serde_json::Map<String, Value> = fighters.iter().filter(|one| one.1["value"].as_i64() < Some(MASTERY.0)).map(|one| (one.1["key"].string(), MASTERY.0.into())).collect();
    sheet.panels.push(panel("mastery", "Mastery of the fighters", fighters.into_iter().map(|one| one.1).collect(), "From 0 to 7. A fighter shows here once you have played it."));
    let wishes = all.props("MythicalOrbData").map(|orbs| pairs(orbs, "OrbData")).unwrap_or_default();
    let balls: Vec<Value> = DRAGONS.iter().filter_map(|(id, name)| {
        let orbs = wishes.iter().find(|one| key(&one.0) == *id).and_then(|one| inside(&one.1))?;
        let held = if let Some(Data::List(list)) = orbs.get("PosessedList") { list.len() } else { 0 };
        Some(noted(toggle(id, &format!("{name}: the seven Dragon Balls"), held >= BALLS), &format!("{held} of {BALLS}")))
    }).collect();
    if !balls.is_empty() { sheet.panels.push(panel("balls", "Dragon Balls", balls, "To call the dragon and make a wish.")) }
    let tasks = all.props("MissionUserData").map(|missions| pairs(missions, "MissionModeUserDataList")).unwrap_or_default();
    let missions: Vec<Value> = MISSIONS.iter().filter_map(|(id, label)| {
        let list = tasks.iter().find(|one| key(&one.0) == *id).and_then(|one| inside(&one.1))?;
        let (left, whole) = (left(list), pairs(list, "MissionUserData").len());
        (whole > 0).then(|| noted(toggle(id, label, left == 0), &format!("{} of {whole} done", whole - left)))
    }).collect();
    if !missions.is_empty() { sheet.panels.push(panel("missions", "Missions", missions, "The rewards are then to be taken in the game.")) }

    let rich = sheet.below(&[("Money", RICH)]);
    sheet.button("money", "Zeni", "coin", "99,999,999 Zeni for the shop.", json!({ "fields": rich }));
    let frames = sheet.below(&[("ZItemFrameMax", 7), ("EmoteFrameMax", 4)]);
    sheet.button("strong", "Every fighter at the top", "star", "The highest mastery for each fighter you have played, and the seven ability points.", json!({ "fields": frames, "panels": if low.is_empty() { json!({}) } else { json!({ "mastery": low }) } }));
    for (id, name, icon, note, panels) in [
        ("unlocks", "Unlock everything", "key", "The fighters, the stages, the outfits, the ability items, the shop, the music, the titles and the custom battles.", &["unlocks"][..]),
        ("story", "Every chapter of the story", "book", "The eight stories of Episode Battle, with their other branches.", &["story"]),
        ("balls", "All the Dragon Balls", "gem", "For Shenron, Porunga and Super Shenron.", &["balls"]),
        ("trophies", "Trophies: every mission", "trophy", "Every mission is done: take the rewards in the game, and the trophies that go with them come.", &["missions"]),
    ] {
        let panels = sheet.unticked(panels);
        sheet.button(id, name, icon, note, json!({ "panels": panels }));
    }
    if let Some(record) = all.props("PlayerRecord") {
        for (name, label) in [("TotalPlayMaxCount", "Battles"), ("TotalVictoryCount", "Victories"), ("TotalKillCount", "Fighters beaten")] { sheet.about.push(json!([label, record.number(name) as i64])) }
    }
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes. The save keeps no health, so there is no god mode. Play offline with an edited save.".into());
    Ok(json!({ "editor": "dragon-ball-sparking-zero", "characters": [sheet.json()] }))
}

pub fn catalog() -> Value { json!({}) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut all, rest) = read(path)?;
    let mut done = Vec::new();
    for (name, value) in each(changes, "fields") {
        let Some((_, label, high)) = NUMBERS.iter().find(|number| number.0 == name) else { bail!("Unknown value {name}.") };
        let Some(player) = all.props_mut("PlayerStatusData") else { continue };
        let value = clamp(value, 0, (*high).max(player.number(name) as i64), label)?;
        player.set(name, number(value));
        done.push(format!("{label} = {value}"));
    }
    let panels = changes.key("panels");
    for (list, _) in each(panels, "unlocks").filter(|(_, value)| on(value)) {
        let Some((_, label, _)) = LISTS.iter().find(|one| one.0 == list) else { bail!("Unknown value {list}.") };
        let mut count = 0;
        for one in pairs_mut(&mut all, list).into_iter().flatten().filter_map(|one| inside_mut(&mut one.1)) { if is_locked(one) { unlock(one); count += 1; } }
        done.push(format!("{label}: {count} unlocked"));
    }
    for (who, _) in each(panels, "story").filter(|(_, value)| on(value)) {
        let story = all.props_mut("AdventureIFData").and_then(|story| pairs_mut(story, "CharacterData")).and_then(|stories| stories.iter_mut().find(|one| key(&one.0) == who)).and_then(|one| inside_mut(&mut one.1));
        let Some(story) = story else { bail!("Unknown story {who}.") };
        unlock(story);
        for one in pairs_mut(story, "EventBlockDataMap").into_iter().flatten().filter_map(|one| inside_mut(&mut one.1)) { unlock(one) }
        done.push(format!("Story of {}: open", names("characters").get(who).map_or(who, String::as_str)));
    }
    let mut mastered = Vec::new();
    for (who, value) in each(panels, "mastery") {
        let rank = clamp(value, 0, MASTERY.0, "Mastery")?;
        let Some(one) = pairs_mut(&mut all, "CharacterRecord").into_iter().flatten().find(|one| key(&one.0) == who).and_then(|one| inside_mut(&mut one.1)) else { bail!("Unknown fighter {who}.") };
        let points = one.number("ProficiencyCount") as i64;
        one.set("ProficiencyRank", number(rank));
        // The points follow the rank: full at the top, none below it, and the game counts again.
        one.set("ProficiencyCount", number(if rank == MASTERY.0 { points.max(MASTERY.1) } else { 0 }));
        mastered.push(format!("{}: mastery {rank}", names("characters").get(who).map_or(who, String::as_str)));
    }
    counted(&mut done, "Mastery", mastered);
    for (dragon, _) in each(panels, "balls").filter(|(_, value)| on(value)) {
        let Some((_, name)) = DRAGONS.iter().find(|one| one.0 == dragon) else { bail!("Unknown dragon {dragon}.") };
        let orbs = all.props_mut("MythicalOrbData").and_then(|orbs| pairs_mut(orbs, "OrbData")).and_then(|list| list.iter_mut().find(|one| key(&one.0) == dragon)).and_then(|one| inside_mut(&mut one.1));
        if let Some(Data::List(list)) = orbs.and_then(|orbs| orbs.get_mut("PosessedList")) { *list = (1..=BALLS as i32).map(|ball| Data::Number(ball.to_le_bytes().to_vec())).collect() }
        done.push(format!("{name}: seven Dragon Balls"));
    }
    for (mode, _) in each(panels, "missions").filter(|(_, value)| on(value)) {
        let list = all.props_mut("MissionUserData").and_then(|missions| pairs_mut(missions, "MissionModeUserDataList")).and_then(|lists| lists.iter_mut().find(|one| key(&one.0) == mode)).and_then(|one| inside_mut(&mut one.1));
        let mut count = 0;
        for one in list.and_then(|list| pairs_mut(list, "MissionUserData")).into_iter().flatten().filter_map(|one| inside_mut(&mut one.1)) {
            if one.text("ClearMode") == UNDONE { one.set("ClearMode", Data::Text(DONE.into())); count += 1; }
        }
        done.push(format!("Missions: {count} done"));
    }
    if done.is_empty() { bail!("There is nothing to change.") }
    let written = keep(&file, &close(&Save::pack(&all, &rest))?, |data| Save::inside(&open(data)?).map(|_| ()))?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::super::gvas::made;
    use super::*;

    fn keyed(name: &str) -> Props { made::props(&[made::text("Key", name)]) }
    fn lock(name: &str) -> Props { made::props(&[made::text(name, LOCKED), made::object("UnLockDetail", "Detail", made::props(&[made::flag("bGamePlayUnLock", false), made::flag("bDLCUnLock", false)]))]) }
    fn whole(name: &str, value: i32) -> super::super::gvas::Prop { made::number(name, "IntProperty", value.to_le_bytes().to_vec()) }

    fn made_save() -> Vec<u8> {
        let player = made::props(&[whole("Rank", 2), whole("RankPoint", 30), whole("ZItemFrameMax", 3), whole("Money", 1000)]);
        let story = made::props(&[made::text("UnlockInfo", LOCKED), made::any_map("EventBlockDataMap", vec![(Data::Text("EventBlock_1".into()), Data::Props(lock("UnlockInfo")))])]);
        let record = made::props(&[made::number("ProficiencyCount", "FloatProperty", 5f32.to_le_bytes().to_vec()), whole("ProficiencyRank", 1)]);
        let mission = made::props(&[made::text("ClearMode", UNDONE)]);
        let missions = made::props(&[made::map("MissionUserData", vec![(keyed("MIS_0001_00"), mission)])]);
        let orbs = made::props(&[made::any_map("OrbData", vec![(Data::Text("EDragonType::SH000".into()), Data::Props(made::props(&[made::numbers("PosessedList", &[6, 3])])))])]);
        let all = made::props(&[
            made::text("SlotName", "MainGameSaveData"), made::object("PlayerStatusData", "SSPlayerStatusData", player), made::map("CharacterRecord", vec![(keyed("0000_00"), record)]), made::map("CharacterDataList", vec![(keyed("0000_10"), lock("UnLockMode"))]),
            made::object("AdventureIFData", "Any", made::props(&[made::map("CharacterData", vec![(keyed("0000_40"), story)])])),
            made::object("MissionUserData", "Any", made::props(&[made::any_map("MissionModeUserDataList", vec![(Data::Text("EMenuMissionMode::Trophy".into()), Data::Props(missions))])])), made::object("MythicalOrbData", "Any", orbs),
        ]);
        Save::pack(&all, &[0; 4])
    }

    #[test]
    fn a_new_save_is_hidden_read_and_finished() {
        let clear = made_save();
        for size in [clear.len(), 200, 33] { let part = &clear[..size]; assert_eq!(open(&close(part).unwrap()).unwrap(), part); }
        let folder = tests_folder("sparking-zero");
        std::fs::write(folder.join("MainGameSaveData"), close(&clear).unwrap()).unwrap();
        let one = inspect(&folder).unwrap()["characters"][0].clone();
        assert_eq!((one["fields"][0]["value"].as_i64(), one["panels"][1]["entries"][0]["key"].text()), (Some(1000), "0000_40"));
        assert!(one["panels"][0]["entries"][0]["note"].text().ends_with("0 of 1 open: Goku (Z - Mid)"));
        for preset in crate::js::list(&one["presets"]) { apply(&folder, &preset["changes"]).unwrap(); }
        let after = inspect(&folder).unwrap()["characters"][0].clone();
        assert!(crate::js::list(&after["presets"]).is_empty(), "{}", after["presets"]);
        let mut wrong = std::fs::read(folder.join("MainGameSaveData")).unwrap();
        wrong[5] ^= 1;
        std::fs::write(folder.join("MainGameSaveData"), wrong).unwrap();
        assert!(inspect(&folder).is_err());
    }
}
