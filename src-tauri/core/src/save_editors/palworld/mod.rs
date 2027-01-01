//! Palworld: a folder with a world, its settings, and a file for each player.
//!
//! GarlicTransfer Enhanced's own editor, for the saves of a PS5. What the lists
//! of the game hold comes from palworld-save-tools by cheahjs (MIT) and
//! PalStudio by oMaN-Rod (GPL-3.0), whose tables name the items, the
//! technologies and the Pals.
//!
//! ```text
//! <world>.Level        everyone, the Pals, every chest
//! <world>-<player>     points, technologies, places found, which bags are theirs
//! <world>.WorldOption  the rules of the world       <world>.LocalData  the map
//! file = size, packed size, "PlM1" Oodle or "PlZ1" zlib, an Unreal Engine 5 save
//! ```
use super::common::*;
use super::gvas::{Data, Extra, Props, Save};
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files, kraken};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

mod pals;
mod bases;
mod storage;

type Guid = [u8; 16];

const HEAD: usize = 12;
const OODLE: &[u8] = b"PlM1";
const ZLIB: &[u8] = b"PlZ1";
const BIGGEST: usize = 512 << 20;

fn odd() -> Error { Error::new("This save is not laid out like the ones this editor knows: nothing can be changed safely.") }

// ---- The files ----

fn unpack(file: &[u8]) -> Result<Vec<u8>> {
    let wrong = || Error::new("This is not a save of Palworld.");
    let kind = file.get(8..HEAD).ok_or_else(wrong)?;
    let size = file.u32(0)? as usize;
    if size > BIGGEST { return Err(wrong()) }
    let damaged = |_| Error::new("This save is damaged: it cannot be opened.");
    let mut data = Vec::new();
    if kind == OODLE {
        data.resize(size, 0);
        let read = oozextract::Extractor::new().read_from_slice(&file[HEAD..], &mut data).map_err(|_| damaged(()))?;
        data.truncate(read);
    } else if kind == ZLIB {
        flate2::read::ZlibDecoder::new(&file[HEAD..]).take(size as u64 + 1).read_to_end(&mut data).map_err(|_| damaged(()))?;
    } else { return Err(wrong()) }
    if data.len() != size { return Err(damaged(())) }
    Ok(data)
}

/// Packed like the file was: with Oodle, or zlib for the settings of the world. A save never
/// grows more than what was added to it.
fn pack(data: &[u8], like: &[u8]) -> Result<Vec<u8>> {
    let kind = if like.get(8..HEAD) == Some(ZLIB) { ZLIB } else { OODLE };
    let mut file = vec![0; HEAD];
    if kind == ZLIB {
        let mut packer = flate2::write::ZlibEncoder::new(file, flate2::Compression::default());
        packer.write_all(data)?;
        file = packer.finish()?;
    } else {
        for block in kraken::blocks(data) { file.extend(block) }
    }
    let size = file.len() - HEAD;
    file.set(0, &(data.len() as u32).to_le_bytes())?;
    file.set(4, &(size as u32).to_le_bytes())?;
    file.set(8, kind)?;
    Ok(file)
}

fn open(file: &Path) -> Result<Save> { Save::read(&unpack(&files::read(file)?)?) }

/// The number of a world, or of a player: 32 characters.
fn is_number(text: &str) -> bool { text.len() == 32 && text.bytes().all(|one| one.is_ascii_hexdigit()) }

/// The world a file belongs to, and what it is there. The copies the game keeps
/// start with a date: they are not this.
fn part(name: &str) -> Option<(&str, &str)> {
    let (world, rest) = (name.get(..32)?, name.get(32..)?);
    let known = ["Level", "LevelMeta", "LocalData", "WorldOption"];
    (is_number(world) && (rest.strip_prefix('.').is_some_and(|rest| known.iter().any(|one| one.eq_ignore_ascii_case(rest))) || rest.strip_prefix('-').is_some_and(|rest| is_number(rest) || pals::is_dimension(rest)))).then(|| (world, &rest[1..]))
}

fn belongs(name: &str) -> bool { part(name).is_some() || pals::is_global(name) }

/// The world opens the folder.
pub fn is_save(name: &str) -> bool { part(name).is_some_and(|(_, part)| part.eq_ignore_ascii_case("Level")) }

fn folder_of(path: &Path) -> Result<PathBuf> {
    let file = file_of(path, &is_save, "No world of Palworld here: choose the decrypted folder of the save (SaveData).")?;
    Ok(file.parent().unwrap_or(path).to_path_buf())
}

pub fn files_of(path: &Path) -> Result<Vec<PathBuf>> {
    Ok(files::entries(&folder_of(path)?)?.into_iter().filter(|entry| entry.file && belongs(&entry.name)).map(|entry| entry.path).collect())
}

// ---- Names ----

const WEAPONS: &str = "Weapons";
const KEYS: &str = "Key items";
/// Each one is a thing of its own, with its wear.
const APART: [&str; 3] = [WEAPONS, "Armor", "Accessories, gliders and shields"];
/// How a row of the table ends when the thing keeps its own record (1: it only wears out).
const LOADED: i64 = 2;
const EGG: i64 = 3;

fn items() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| table("palworld"))
}

/// The row of a thing, by the name its version of the game gives it.
fn row_of(id: &str) -> Option<(&'static str, &'static Value)> {
    known().get(id).or_else(|| known().get(world_table()["renamed"][id].as_str()?)).copied()
}

/// {number: (category, row)}
fn known() -> &'static HashMap<&'static str, (&'static str, &'static Value)> {
    static KNOWN: OnceLock<HashMap<&'static str, (&'static str, &'static Value)>> = OnceLock::new();
    KNOWN.get_or_init(|| items().rows().flat_map(|(category, rows)| rows.iter().map(move |row| (row[0].text(), (category, row)))).collect())
}

fn world_table() -> &'static Value {
    static TABLE: OnceLock<Table> = OnceLock::new();
    &TABLE.get_or_init(|| table("palworld-world")).0
}

fn pal_name(id: &str) -> String {
    let plain = ["BOSS_", "Boss_", "PREDATOR_", "GYM_", "RAID_"].iter().fold(id, |id, start| id.strip_prefix(start).unwrap_or(id));
    let name = world_table()["pals"][plain].string();
    let name = if name.is_empty() { plain.to_string() } else { name };
    if plain == id { name } else { format!("{name} (alpha)") }
}

/// The experience a level starts at.
fn experience(list: &str, level: i64) -> i64 {
    world_table()[list][(level - 1).clamp(0, HIGHEST - 1) as usize].as_i64().unwrap_or(0)
}

const HIGHEST: i64 = 80;
/// What the byte of a level holds: modded Pals and players go above the level 80 of the game.
const LEVEL_MOST: i64 = 255;
/// The level every version of the PS5 game reaches.
const SAFE: i64 = 55;

/// (name in the save, label): the points of each level, then those of the elixirs.
const STATUS: [(&str, &str); 6] = [("最大HP", "Health"), ("最大SP", "Stamina"), ("攻撃力", "Attack"), ("所持重量", "Weight"), ("作業速度", "Work speed"), ("捕獲率", "Capture power (effigies)")];
const STATUS_MOST: i64 = 50;
const CAPTURE_MOST: i64 = 10;
const POINTS_MOST: i64 = 99_999;
const MONEY_MOST: i64 = 99_999_999;

/// (setting, label, percent of the button "God mode")
const RULES: [(&str, &str, Option<i64>); 17] = [
    ("PlayerDamageRateDefense", "Damage you take", Some(0)), ("PalDamageRateDefense", "Damage your Pals take", Some(0)), ("PlayerStaminaDecreaceRate", "Your stamina use", Some(0)), ("PalStaminaDecreaceRate", "Stamina use of the Pals", Some(0)),
    ("PlayerStomachDecreaceRate", "Your hunger", Some(0)), ("PalStomachDecreaceRate", "Hunger of the Pals", Some(0)), ("PlayerDamageRateAttack", "Damage you deal", None), ("PalDamageRateAttack", "Damage the Pals deal", None),
    ("PlayerAutoHPRegeneRate", "Your health coming back", None), ("PalAutoHPRegeneRate", "Health of the Pals coming back", None), ("EquipmentDurabilityDamageRate", "Wear of the equipment", Some(0)), ("ItemWeightRate", "Weight of the items", None),
    ("ExpRate", "Experience", None), ("PalCaptureRate", "Capture of the Pals", None), ("CollectionDropRate", "Gathered items", None), ("EnemyDropItemRate", "Dropped items", None), ("WorkSpeedRate", "Work speed", None),
];
const RULE_MOST: i64 = 10_000;
const RULE: &str = "World rules (%)";
const PENALTY: &str = "EPalOptionWorldDeathPenalty";
const NO_PENALTY: &str = "EPalOptionWorldDeathPenalty::None";
const DIFFICULTY: &str = "EPalOptionWorldDifficulty";

// ---- Values ----

/// A whole number of the save, of any size.
fn whole(props: &Props, name: &str) -> i64 { props.number(name) as i64 }

fn put_int(props: &mut Props, name: &str, value: i64) { props.put(name, "IntProperty", Extra::None, Data::Number((value as i32).to_le_bytes().to_vec())) }

fn put_byte(props: &mut Props, name: &str, value: i64) { props.put(name, "ByteProperty", Extra::One("None".into()), Data::Number(vec![value as u8])) }

fn put_float(props: &mut Props, name: &str, value: f32) { props.put(name, "FloatProperty", Extra::None, Data::Number(value.to_le_bytes().to_vec())) }

fn put_enum(props: &mut Props, name: &str, kind: &str, value: &str) { props.put(name, "EnumProperty", Extra::One(kind.into()), Data::Text(value.into())) }

fn put_names(props: &mut Props, name: &str, values: &[&str]) { props.put(name, "ArrayProperty", Extra::One("NameProperty".into()), Data::List(values.iter().map(|value| Data::Text((*value).into())).collect())) }

fn number(props: &Props, name: &str) -> Option<Guid> { match props.get(name) { Some(Data::Bytes(raw)) => raw.at(0).ok(), _ => None } }

/// The names a map or a list of the save holds.
fn names_in(props: &Props, name: &str) -> HashSet<String> {
    let text = |data: &Data| match data { Data::Text(text) => Some(text.value.clone()), _ => None };
    match props.get(name) {
        Some(Data::Map(map)) => map.iter().filter(|(_, on)| matches!(on, Data::Bool(true))).filter_map(|(name, _)| text(name)).collect(),
        Some(Data::List(list)) => list.iter().filter_map(text).collect(),
        _ => HashSet::new(),
    }
}

/// Every name marked in a map of the save; how many are new.
fn mark(props: &mut Props, name: &str, wanted: &[&str]) -> usize {
    if props.get(name).is_none() { props.put(name, "MapProperty", Extra::Two("NameProperty".into(), "BoolProperty".into()), Data::Map(Vec::new())) }
    let known = names_in(props, name);
    let Some(Data::Map(map)) = props.get_mut(name) else { return 0 };
    let new: Vec<&&str> = wanted.iter().filter(|one| !known.contains(**one)).collect();
    map.retain(|(name, _)| !matches!(name, Data::Text(text) if new.iter().any(|one| **one == text.value)));
    map.extend(new.iter().map(|one| (Data::Text((**one).into()), Data::Bool(true))));
    new.len()
}

fn table_names(list: &str) -> Vec<&'static str> { crate::js::list(&world_table()[list]).iter().map(Js::text).collect() }

/// The technologies of this version of the game: the newest ones came with 1.0.
fn technologies(player: &Save) -> Vec<&'static str> {
    const NEW: f64 = 101.0;
    const OLD_TOP: i64 = 60;
    let top = if player.props.number("Version") >= NEW { HIGHEST } else { OLD_TOP };
    crate::js::list(&world_table()["technologies"]).iter().filter(|row| row[1].as_i64() <= Some(top)).map(|row| row[0].text()).collect()
}

// ---- The bags ----

/// (name in the save, name on the page)
const BAGS: [(&str, &str); 5] = [("CommonContainerId", "Bag"), ("EssentialContainerId", "Key items"), ("WeaponLoadOutContainerId", "Weapons in hand"), ("PlayerEquipArmorContainerId", "Worn"), ("FoodEquipContainerId", "Food pouch")];
const MONEY: &str = "Money";

/// A slot: place (4), how many (4), name, world and number of its record (32), then the rest.
struct Slot { place: i64, count: i64, name: String, rest: Vec<u8> }

impl Slot {
    fn read(raw: &[u8]) -> Option<Self> {
        let size = usize::try_from(raw.i32(8).ok()?).ok()?;
        let name = raw.get(12..12 + size)?;
        let name = String::from_utf8(name[..size.saturating_sub(1)].to_vec()).ok()?;
        let rest = raw.get(12 + size..).filter(|rest| rest.len() >= 32)?.to_vec();
        Some(Self { place: raw.i32(0).ok()?.into(), count: raw.i32(4).ok()?.into(), name, rest })
    }

    fn write(&self) -> Vec<u8> {
        [&(self.place as i32).to_le_bytes()[..], &(self.count as i32).to_le_bytes(), &text(&self.name), &self.rest].concat()
    }

    fn record(&self) -> Guid { self.rest.at(16).unwrap_or_default() }

    fn full(&self) -> bool { !self.name.is_empty() && self.name != "None" && self.count > 0 }
}

/// How the lists of the game write a name.
fn text(name: &str) -> Vec<u8> { [&(name.len() as u32 + 1).to_le_bytes()[..], name.as_bytes(), &[0]].concat() }

fn raw(props: &Props) -> Option<&[u8]> { match props.get("RawData") { Some(Data::Bytes(raw)) => Some(raw), _ => None } }

fn set_raw(props: &mut Props, data: Vec<u8>) -> Result<()> {
    let Some(Data::Bytes(raw)) = props.get_mut("RawData") else { return Err(odd()) };
    *raw = data;
    Ok(())
}

fn world_of(level: &Save) -> Result<&Props> { level.props.props("worldSaveData").ok_or_else(odd) }

fn world_mut(level: &mut Save) -> Result<&mut Props> { level.props.props_mut("worldSaveData").ok_or_else(odd) }

/// {number of a bag: its place in the list of bags}
fn bag_places(level: &Save) -> Result<HashMap<Guid, usize>> {
    let Some(Data::Map(bags)) = world_of(level)?.get("ItemContainerSaveData") else { return Err(odd()) };
    Ok(bags.iter().enumerate().filter_map(|(at, (key, _))| match key { Data::Props(key) => Some((number(key, "ID")?, at)), _ => None }).collect())
}

fn bag_at(level: &Save, at: usize) -> Result<&Props> {
    match world_of(level)?.get("ItemContainerSaveData") { Some(Data::Map(bags)) => match bags.get(at) { Some((_, Data::Props(bag))) => Ok(bag), _ => Err(odd()) }, _ => Err(odd()) }
}

fn bag_mut(level: &mut Save, at: usize) -> Result<&mut Props> {
    match world_mut(level)?.get_mut("ItemContainerSaveData") { Some(Data::Map(bags)) => match bags.get_mut(at) { Some((_, Data::Props(bag))) => Ok(bag), _ => Err(odd()) }, _ => Err(odd()) }
}

/// The places of the bags of a player, in the order of BAGS.
fn bags_of(player: &Save, level: &Save) -> Result<Vec<Option<usize>>> {
    let data = player.props.props("SaveData").ok_or_else(odd)?;
    // The first versions of the game wrote it with another letter.
    let info = data.props("InventoryInfo").or_else(|| data.props("inventoryInfo")).ok_or_else(odd)?;
    let places = bag_places(level)?;
    Ok(BAGS.iter().map(|(name, _)| places.get(&number(info.props(name)?, "ID")?).copied()).collect())
}

/// The number of a record in the list of worn things, what it is, and the rest.
fn record(raw: &[u8]) -> Option<(Guid, usize)> {
    let size = usize::try_from(raw.i32(32).ok()?).ok()?;
    Some((raw.at(16).ok()?, 36 + size))
}

/// The wear is after four bytes; what a new weapon and a new armor look like.
const WEAR: usize = 4;
const WEAPON_SIZE: usize = 20;
const ARMOR_SIZE: usize = 12;

// ---- The people and the Pals ----

fn people(level: &Save) -> Result<&[(Data, Data)]> { match world_of(level)?.get("CharacterSaveParameterMap") { Some(Data::Map(people)) => Ok(people), _ => Err(odd()) } }

fn people_mut(level: &mut Save) -> Result<&mut Vec<(Data, Data)>> { match world_mut(level)?.get_mut("CharacterSaveParameterMap") { Some(Data::Map(people)) => Ok(people), _ => Err(odd()) } }

/// Someone of the world: their values, and what follows them.
struct Someone { all: Props, rest: Vec<u8> }

impl Someone {
    fn read(value: &Data) -> Option<Self> {
        let Data::Props(value) = value else { return None };
        let (all, rest) = Save::inside(raw(value)?).ok()?;
        all.props("SaveParameter")?;
        Some(Self { all, rest })
    }

    fn write(&self, value: &mut Data) -> Result<()> { match value { Data::Props(value) => set_raw(value, Save::pack(&self.all, &self.rest)), _ => Err(odd()) } }

    fn values(&self) -> Result<&Props> { self.all.props("SaveParameter").ok_or_else(odd) }

    fn values_mut(&mut self) -> Result<&mut Props> { self.all.props_mut("SaveParameter").ok_or_else(odd) }
}

fn key_number(key: &Data, name: &str) -> Option<Guid> { match key { Data::Props(key) => number(key, name), _ => None } }

fn points(values: &Props, list: &str, name: &str) -> Option<i64> {
    values.structs(list).find(|one| one.text("StatusName") == name).map(|one| whole(one, "StatusPoint"))
}

/// Where a Pal is kept: the number of its box, and its place there.
fn kept_in(pal: &Props) -> Option<(Guid, i64)> {
    let slot = pal.props("SlotId").or_else(|| pal.props("SlotID"))?;
    Some((number(slot.props("ContainerId")?, "ID")?, whole(slot, "SlotIndex")))
}

/// What a Pal can be raised to: (name in the save, label, highest)
const TALENTS: [(&str, &str); 3] = [("Talent_HP", "Health talent"), ("Talent_Shot", "Attack talent"), ("Talent_Defense", "Defense talent")];
const SOULS: [(&str, &str); 4] = [("Rank_HP", "Health souls"), ("Rank_Attack", "Attack souls"), ("Rank_Defence", "Defense souls"), ("Rank_CraftSpeed", "Work speed souls")];
const TALENT_MOST: i64 = 100;
const SOUL_MOST: i64 = 20;
const STARS: i64 = 4;
/// The points of the tenth heart.
const TRUST: i64 = 200_000;
const ILL: [&str; 5] = ["PalReviveTimer", "PhysicalHealth", "WorkerSick", "HungerType", "DecreaseFullStomachRates"];
const FIGHTER: [&str; 4] = ["Legend", "PAL_ALLAttack_up3", "PAL_ALLAttack_up2", "Noukin"];
const WORKER: [&str; 4] = ["CraftSpeed_up3", "CraftSpeed_up2", "PAL_FullStomach_Down_3", "PAL_Sanity_Down_3"];

/// (line, label, what it says)
const RAISE: [(&str, &str, &str); 8] = [
    ("level", "Level 55", "The Pals above it stay as they are."), ("talents", "Perfect talents", "100 in health, attack and defense."), ("souls", "Every soul of the Statue of Power", "20 in health, attack, defense and work speed."), ("stars", "Four stars", "As condensed to the end."),
    ("trust", "Best friends", "The highest trust, for the versions of the game that have it."), ("heal", "Healed, fed and calm", "No more sick or fallen Pals."),
    ("fighter", "Party: Legend, Demon God, Ferocious, Musclehead", "They take the place of the four passive skills of the Pals with you."), ("worker", "Bases: the best working skills", "They take the place of the four passive skills of the Pals of your bases."),
];

/// Where the Pals of a player are.
struct Boxes { party: Option<Guid>, storage: Option<Guid> }

impl Boxes {
    fn of(player: &Save) -> Result<Self> {
        let data = player.props.props("SaveData").ok_or_else(odd)?;
        let of = |name: &str| data.props(name).and_then(|one| number(one, "ID"));
        Ok(Self { party: of("OtomoCharacterContainerId"), storage: of("PalStorageContainerId") })
    }
}

/// Whether a line of RAISE is for this Pal, and still has something to do.
fn left(pal: &Props, line: &str, boxes: &Boxes) -> bool {
    let place = kept_in(pal).map(|place| place.0);
    let skills = |wanted: &[&str]| { let held = names_in(pal, "PassiveSkillList"); wanted.iter().any(|skill| !held.contains(*skill)) };
    match line {
        "level" => whole(pal, "Level") < SAFE,
        "talents" => TALENTS.iter().any(|(name, _)| whole(pal, name) < TALENT_MOST),
        "souls" => SOULS.iter().any(|(name, _)| whole(pal, name) < SOUL_MOST),
        "stars" => whole(pal, "Rank") < STARS + 1,
        "trust" => whole(pal, "FriendshipPoint") < TRUST,
        "heal" => ILL.iter().any(|name| pal.get(name).is_some()) || pal.get("SanityValue").is_some_and(|_| pal.number("SanityValue") < 100.0),
        "fighter" => place.is_some() && place == boxes.party && skills(&FIGHTER),
        "worker" => place.is_some() && place != boxes.party && place != boxes.storage && skills(&WORKER),
        _ => false,
    }
}

fn raise(pal: &mut Props, line: &str) {
    match line {
        "level" => set_level(pal, SAFE, "palExperience"),
        "talents" => TALENTS.iter().for_each(|(name, _)| put_byte(pal, name, TALENT_MOST)),
        "souls" => SOULS.iter().for_each(|(name, _)| put_byte(pal, name, SOUL_MOST)),
        "stars" => put_byte(pal, "Rank", STARS + 1),
        "trust" => put_int(pal, "FriendshipPoint", TRUST),
        "heal" => {
            for name in ILL { pal.remove(name); }
            put_float(pal, "SanityValue", 100.0);
        }
        "fighter" => put_names(pal, "PassiveSkillList", &FIGHTER),
        _ => put_names(pal, "PassiveSkillList", &WORKER),
    }
}

/// A level goes with its experience; more than it needs stays.
fn set_level(values: &mut Props, level: i64, list: &str) {
    put_byte(values, "Level", level);
    let (now, start, next) = (whole(values, "Exp"), experience(list, level), experience(list, level + 1));
    if now < start || level < HIGHEST && now >= next && list == "palExperience" { values.put("Exp", "Int64Property", Extra::None, Data::Number(start.to_le_bytes().to_vec())) }
}

// ---- A world and its players ----

struct Folder { path: PathBuf, names: Vec<String> }

impl Folder {
    fn read(path: &Path) -> Result<Self> {
        let path = folder_of(path)?;
        let names = files::entries(&path)?.into_iter().filter(|entry| entry.file && belongs(&entry.name)).map(|entry| entry.name).collect();
        Ok(Self { path, names })
    }

    fn worlds(&self) -> impl Iterator<Item = &str> { self.names.iter().filter_map(|name| part(name).filter(|(_, part)| *part == "Level").map(|(world, _)| world)) }

    fn players<'a>(&'a self, world: &'a str) -> impl Iterator<Item = &'a str> { self.names.iter().filter(move |name| part(name).is_some_and(|(of, part)| of == world && is_number(part))).map(String::as_str) }

    /// What the player called a world.
    fn title(&self, world: &str) -> String {
        self.named(world, "LevelMeta").and_then(|file| open(&file).ok()).and_then(|meta| Some(meta.props.props("SaveData")?.text("WorldName").to_string())).filter(|name| !name.is_empty()).unwrap_or_else(|| "World".into())
    }

    fn named(&self, world: &str, part: &str) -> Option<PathBuf> {
        let name = format!("{world}.{part}");
        self.names.contains(&name).then(|| self.path.join(name))
    }
}

fn is_player(values: &Props) -> bool { values.flag("IsPlayer") }

fn settings(options: &Save) -> Option<&Props> { options.props.props("OptionWorldData")?.props("Settings") }

fn sheet(name: &str, player: &Save, level: &Save, world: &World) -> Result<Sheet> {
    let mut sheet = Sheet { id: name.into(), file: name.into(), place: world.name.clone(), apart: APART.to_vec(), panels_name: "Pals, map and technologies", ..Sheet::default() };
    let data = player.props.props("SaveData").ok_or_else(odd)?;
    let uid = number(data, "PlayerUId").ok_or_else(odd)?;
    let boxes = Boxes::of(player)?;
    sheet.name = "Player".into();
    sheet.add = items().categories();
    // The player, then the Pals.
    let (mut todo, mut pals) = ([0usize; RAISE.len()], 0);
    for (key, value) in people(level)? {
        let Some(someone) = Someone::read(value) else { continue };
        let values = someone.values()?;
        if is_player(values) {
            if key_number(key, "PlayerUId") != Some(uid) { continue }
            if !values.text("NickName").is_empty() { sheet.name = values.text("NickName").into() }
            let now = whole(values, "Level").max(1);
            sheet.fields.push(noted(level_field(now), "Your version of the game has its own highest level: 55 for the oldest ones, 80 now. Above it (255 at most) is for modded saves."));
            let left = whole(values, "UnusedStatusPoint");
            sheet.fields.push(labeled(field("unused", left, "Status points", 0, POINTS_MOST.max(left)), "To spend"));
            for (list, group) in STATUS_LISTS {
                for (at, (name, label)) in STATUS.iter().enumerate() {
                    let Some(now) = points(values, list, name) else { continue };
                    let most = if at == STATUS.len() - 1 { CAPTURE_MOST } else { STATUS_MOST };
                    sheet.fields.push(labeled(field(&format!("{list}:{at}"), now, group, 0, most.max(now)), label));
                }
            }
        } else if number(values, "OwnerPlayerUId") == Some(uid) {
            pals += 1;
            for (at, (line, ..)) in RAISE.iter().enumerate() { todo[at] += usize::from(self::left(values, line, &boxes)) }
        }
    }
    for (key, label) in [("TechnologyPoint", "Technology points"), ("bossTechnologyPoint", "Ancient technology points")] {
        let now = whole(data, key);
        sheet.fields.push(labeled(field(key, now, "Technology", 0, POINTS_MOST.max(now)), label));
    }
    bags(&mut sheet, player, level)?;
    rules(&mut sheet, world);
    // The panels.
    let lines = RAISE.iter().zip(todo).map(|((line, label, note), left)| noted(toggle(line, label, left == 0), &format!("{note} {left} of {pals} to change."))).collect();
    sheet.panels.push(panel("pals", "Every Pal you own", lines, ""));
    sheet.panels.push(panel("world", "Map and technologies", world_lines(player, data, world), ""));
    sheet.about = vec![json!(["Pals", pals.to_string()])];
    presets(&mut sheet);
    Ok(sheet)
}

const STATUS_LISTS: [(&str, &str); 2] = [("GotStatusPointList", "Status points"), ("GotExStatusPointList", "Elixirs")];

fn level_field(now: i64) -> Value { labeled(field("level", now, "Player", 1, LEVEL_MOST), "Level") }

/// A bag, a chest: where it is, its name, and what it accepts.
pub struct Kept { pub place: Option<usize>, pub label: String, pub takes: bool, pub keys: bool }

fn carried(player: &Save, level: &Save) -> Result<Vec<Kept>> {
    Ok(bags_of(player, level)?.into_iter().zip(BAGS).enumerate().map(|(at, (place, (_, label)))| Kept { place, label: label.into(), takes: at == 0, keys: at == 1 }).collect())
}

/// Lists what the bags hold; the gold of the player is a number of its own.
fn show_items(sheet: &mut Sheet, kept: &[Kept], level: &Save, chests: bool) -> Result<Option<i64>> {
    let mut money = None;
    for (bag, one) in kept.iter().enumerate() {
        let Some(place) = one.place else { continue };
        for slot in bag_at(level, place)?.structs("Slots").filter_map(raw).filter_map(Slot::read).filter(Slot::full) {
            if slot.name == MONEY && !chests { *money.get_or_insert(0) += slot.count; continue }
            let (category, name, most) = match row_of(&slot.name) { Some((category, row)) => (category, row[1].string(), row[2].as_i64().unwrap_or(1)), None => (OTHER, slot.name.clone(), slot.count) };
            let at = format!("{bag}:{}", slot.place);
            let name = if bag > 1 && !chests { format!("{name} ({})", one.label.to_lowercase()) } else { name };
            let item = if APART.contains(&category) || slot.record() != Guid::default() { single(at, slot.name, &name, category) } else { stack(at, slot.name, &name, category, slot.count, most) };
            sheet.items.push(if chests { noted(item, &one.label) } else { item });
        }
    }
    Ok(money)
}

fn bags(sheet: &mut Sheet, player: &Save, level: &Save) -> Result<()> {
    let money = show_items(sheet, &carried(player, level)?, level, false)?.unwrap_or(0);
    sheet.fields.insert(0, labeled(field("money", money, "Player", 0, MONEY_MOST.max(money)), "Gold coins"));
    Ok(())
}
const OTHER: &str = "Spheres, medicine and other items";

fn rules(sheet: &mut Sheet, world: &World) {
    let Some(settings) = world.options.as_ref().and_then(settings) else { return };
    for (key, label, _) in RULES {
        // What the game leaves out is as usual.
        let now = if settings.get(key).is_some() { (settings.number(key) * 100.0).round() as i64 } else { 100 };
        sheet.fields.push(labeled(field(key, now, RULE, 0, RULE_MOST.max(now)), label));
    }
}

fn world_lines(player: &Save, data: &Props, world: &World) -> Vec<Value> {
    let empty = Props::default();
    let records = data.props("RecordData").unwrap_or(&empty);
    let mut lines = Vec::new();
    for (id, label, held, wanted) in [("travel", "Every fast travel point", names_in(records, TRAVEL), table_names("fastTravel")), ("notes", "Every journal", names_in(records, NOTES), table_names("notes")), ("technologies", "Every technology", names_in(data, TECHNOLOGIES), technologies(player))] {
        let left = wanted.iter().filter(|name| !held.contains(**name)).count();
        lines.push(noted(toggle(id, label, left == 0), &format!("{} of {}.", wanted.len() - left, wanted.len())));
    }
    if let Some(hidden) = world.hidden { lines.push(noted(toggle("map", "The whole map in sight", hidden == 0), "")) }
    if let Some(settings) = world.options.as_ref().and_then(settings) { lines.push(toggle("penalty", "Nothing lost on death", settings.text("DeathPenalty") == NO_PENALTY)) }
    lines
}
const TRAVEL: &str = "FastTravelPointUnlockFlag";
const NOTES: &str = "NoteObtainForInstanceFlag";
const TECHNOLOGIES: &str = "UnlockedRecipeTechnologyNames";

fn presets(sheet: &mut Sheet) {
    let god: Map<String, Value> = RULES.iter().filter_map(|(key, _, god)| god.map(|god| (key, god))).filter(|(key, god)| sheet.fields.iter().any(|field| field["key"] == **key && field["value"] != *god)).map(|(key, god)| (key.to_string(), god.into())).collect();
    sheet.button("god", "God mode (to try)", "shield", "0% of damage, stamina, hunger and wear, for you and your Pals: they are the settings of the world.", json!({ "fields": god }));
    let strong: Map<String, Value> = sheet.fields.iter().filter(|field| ["Status points", "Elixirs"].contains(&field["group"].text()) && field["key"] != "unused" && field["value"].as_i64() < field["max"].as_i64()).map(|field| (field["key"].string(), field["max"].clone())).collect();
    sheet.button("strong", "Every status at the top", "star", "50 points in each status and each elixir, and the whole capture power.", json!({ "fields": strong }));
    let rich = sheet.below(&[("money", MONEY_MOST), ("TechnologyPoint", 9999), ("bossTechnologyPoint", 9999)]);
    sheet.button("money", "Gold and technology points", "coin", "99,999,999 gold coins, 9,999 points of each technology.", json!({ "fields": rich }));
    // One key or one plan is enough.
    let few: HashSet<String> = sheet.items.iter().filter(|item| [KEYS, "Schematics"].contains(&item["category"].text())).map(|item| item["ref"].string()).collect();
    let mut stacks = sheet.stacks();
    stacks.retain(|key, _| !few.contains(key));
    sheet.button("stacks", "Fill every stack", "bag", "The most of each thing you carry, except the keys and the plans.", json!({ "quantities": stacks }));
    let pals = sheet.unticked(&["pals"]);
    sheet.button("pals", "Every Pal at the top", "sword", "Level 55, perfect talents, souls, stars, trust and the best passive skills.", json!({ "panels": pals }));
    let world = sheet.unticked(&["world"]);
    sheet.button("world", "The whole map and every technology", "map", "Fast travel, journals, map and technologies.", json!({ "panels": world }));
}

/// What the players of a world share.
struct World { name: String, options: Option<Save>, hidden: Option<usize> }

/// The fog of the map: one list, or one for each map since 1.0.
fn fog(local: &mut Save) -> Vec<&mut Vec<u8>> {
    let Some(data) = local.props.props_mut("SaveData") else { return Vec::new() };
    let mut found = Vec::new();
    for prop in &mut data.0 {
        match (prop.name.value.as_str(), &mut prop.data) {
            ("WorldMapMaskTextureV4", Data::Bytes(mask)) => found.push(mask),
            ("WorldMapUISaveDataMap", Data::Map(maps)) => found.extend(maps.iter_mut().filter_map(|(_, map)| match map { Data::Props(map) => match map.get_mut("MaskTextureData") { Some(Data::Bytes(mask)) => Some(mask), _ => None }, _ => None })),
            _ => {}
        }
    }
    found
}

pub fn inspect(path: &Path) -> Result {
    let folder = Folder::read(path)?;
    let (mut characters, mut failed) = (Vec::new(), None);
    let titles: Vec<(&str, String)> = folder.worlds().map(|world| (world, folder.title(world))).collect();
    for (world, title) in &titles {
        let level = match folder.named(world, "Level").ok_or_else(odd).and_then(|file| open(&file)) { Ok(level) => level, Err(error) => { failed.get_or_insert(error); continue } };
        let hidden = folder.named(world, "LocalData").and_then(|file| open(&file).ok()).and_then(|mut local| { let fog = fog(&mut local); (!fog.is_empty()).then(|| fog.iter().map(|mask| mask.iter().filter(|byte| **byte != 0).count()).sum()) });
        let shared = World { name: title.clone(), options: folder.named(world, "WorldOption").and_then(|file| open(&file).ok()), hidden };
        let others: Vec<&str> = titles.iter().filter(|one| one.0 != *world).map(|one| one.1.as_str()).collect();
        let first = characters.len();
        for name in folder.players(world) {
            let read = |player: Save| Ok(crate::js::merge(&sheet(name, &player, &level, &shared)?.json(), json!({ "creatures": pals::page(&folder, name, &player, &level)?, "tabName": "Player", "world": { "id": world, "name": title } })));
            match open(&folder.path.join(name)).and_then(read) {
                Ok(sheet) => characters.push(sheet),
                Err(error) => { failed.get_or_insert(error); }
            }
        }
        // Once for the world: its bases, and the chest of the guild.
        if let Some(name) = characters.get(first).map(|one: &Value| one["file"].string()) {
            for storage in storage::storages(&level)? { characters.push(crate::js::merge(&storage::sheet(&name, &storage, &shared, &level, &others)?.json(), json!({ "tabName": "Storage", "world": { "id": world, "name": title } }))) }
        }
    }
    match failed {
        Some(error) if characters.is_empty() => Err(error),
        _ if characters.is_empty() => bail!("No player next to this world: the file with two long numbers in its name is missing."),
        _ => Ok(json!({ "editor": "palworld", "characters": characters, "creatures": pals::lists(&folder) })),
    }
}

// ---- Changes ----

fn change_items(kept: &[Kept], level: &mut Save, changes: &Value, money: Option<i64>, done: &mut Vec<String>) -> Result<()> {
    let places: Vec<Option<usize>> = kept.iter().map(|one| one.place).collect();
    let mut bags: Vec<Vec<Slot>> = places.iter().map(|place| Ok(match place { Some(place) => bag_at(level, *place)?.structs("Slots").map(|slot| raw(slot).and_then(Slot::read).ok_or_else(odd)).collect::<Result<_>>()?, None => Vec::new() })).collect::<Result<_>>()?;
    let name_of = |id: &str| row_of(id).map_or_else(|| id.to_string(), |(_, row)| row[1].string());
    fn at<'a>(bags: &'a mut [Vec<Slot>], key: &str) -> Result<&'a mut Slot> {
        let (bag, place) = key.split_once(':').and_then(|(bag, place)| Some((bag.parse::<usize>().ok()?, place.parse::<i64>().ok()?))).ok_or_else(|| Error::new("Unknown item."))?;
        match bags.get_mut(bag).and_then(|bag| bag.iter_mut().find(|slot| slot.place == place)) { Some(slot) => Ok(slot), None => gone() }
    }
    let (mut lines, mut news, mut forgotten) = (Vec::new(), Vec::new(), HashSet::new());
    let removed: HashSet<String> = list(changes, "remove").iter().map(Js::string).collect();
    for (key, value) in each(changes, "quantities").filter(|(key, _)| !removed.contains(*key)) {
        let slot = at(&mut bags, key)?;
        let most = row_of(&slot.name).and_then(|(_, row)| row[2].as_i64()).unwrap_or(1).max(slot.count);
        slot.count = clamp(value, 1, most, "Quantity")?;
        lines.push(format!("{} x{}", name_of(&slot.name), slot.count));
    }
    for key in &removed {
        let slot = at(&mut bags, key)?;
        lines.push(format!("{} removed", name_of(&slot.name)));
        if slot.record() != Guid::default() { forgotten.insert(slot.record()); }
        slot.count = 0;
    }
    for bag in &mut bags { bag.retain(|slot| slot.count > 0 || !slot.full() && slot.name.is_empty()) }
    // What is new: (bag, slot), and the records of what wears out.
    let mut records = Vec::new();
    let rooms: Vec<i64> = places.iter().map(|place| place.map_or(Ok(0), |place| bag_at(level, place).map(|bag| whole(bag, "SlotNum")))).collect::<Result<_>>()?;
    // The first bag of the kind that has room.
    let suits = |bag: usize, keys: bool| if keys && kept.iter().any(|one| one.keys) { kept[bag].keys } else { kept[bag].takes };
    let put = |bags: &mut Vec<Vec<Slot>>, keys: bool, name: &str, count: i64, rest: Vec<u8>| -> Result<()> {
        let free = (0..bags.len()).filter(|bag| suits(*bag, keys)).find_map(|bag| (0..rooms[bag]).find(|place| !bags[bag].iter().any(|slot| slot.place == *place)).map(|place| (bag, place)));
        let Some((bag, place)) = free else {
            let label = (0..kept.len()).find(|bag| suits(*bag, keys)).map_or("Storage", |bag| kept[bag].label.as_str());
            bail!("{label}: no free slot left for {}. Drop something in the game first.", name_of(name))
        };
        bags[bag].push(Slot { place, count, name: name.into(), rest });
        Ok(())
    };
    for one in list(changes, "add") {
        let id = one.key("id").text();
        let Some((category, row)) = known().get(id) else { bail!("Unknown item {id}.") };
        let (kind, most) = (row[3].as_i64().unwrap_or(0), row[2].as_i64().unwrap_or(1).max(1));
        if kind == EGG { bail!("{}: an egg cannot be added.", row[1].text()) }
        let apart = kind != 0 || APART.contains(category);
        let copies = clamp_or(one.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
        let count = if apart { 1 } else { clamp_or(one.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")?.min(most) };
        let keys = *category == KEYS;
        news.push(added(row[1].text(), (!apart).then_some(count), copies));
        // One stack joins the one of the bag; several stay apart.
        if !apart && copies == 1 {
            if let Some(slot) = bags.iter_mut().enumerate().filter(|(bag, _)| suits(*bag, keys)).flat_map(|(_, bag)| bag).find(|slot| slot.name == id) { slot.count = slot.count.max((slot.count + count).min(most)); continue }
        }
        for _ in 0..copies {
            let mut rest = vec![0; EMPTY];
            if kind != 0 {
                let number = files::random::<16>();
                rest[16..32].copy_from_slice(&number);
                let mut record = [&[0; 16][..], &number, &text(id), &[0; WEAR], &(row[4].as_i64().unwrap_or(0) as f32).to_le_bytes()].concat();
                if kind == LOADED { record.extend((row[5].as_i64().unwrap_or(0) as i32).to_le_bytes()); record.extend([0; 4]) }
                record.extend([0; 4]);
                records.push((kind, record));
            }
            put(&mut bags, keys, id, count, rest)?;
        }
    }
    if let Some(money) = money {
        let mut purses: Vec<&mut Slot> = bags.iter_mut().flatten().filter(|slot| slot.name == MONEY).collect();
        match purses.split_first_mut() {
            Some((first, rest)) => { first.count = money; rest.iter_mut().for_each(|slot| slot.count = 0) }
            None if money > 0 => put(&mut bags, false, MONEY, money, vec![0; EMPTY])?,
            None => {}
        }
        bags.iter_mut().for_each(|bag| bag.retain(|slot| slot.name != MONEY || slot.count > 0));
        done.push(format!("Gold coins = {money}"));
    }
    counted(done, "Items", lines);
    counted(done, "New items", news);
    for (bag, place) in bags.iter().zip(places) { if let Some(place) = place { write_bag(level, place, bag)? } }
    keep_records(level, &forgotten, records)
}
/// What follows the name of a thing that does not wear out.
const EMPTY: usize = 52;

/// The slots of a bag; a new one is made like any other of the world.
fn write_bag(level: &mut Save, place: usize, slots: &[Slot]) -> Result<()> {
    let model = |bag: &Props| bag.structs("Slots").next().cloned();
    let like = match model(bag_at(level, place)?) {
        Some(like) => Some(like),
        None => match world_of(level)?.get("ItemContainerSaveData") { Some(Data::Map(bags)) => bags.iter().find_map(|(_, bag)| match bag { Data::Props(bag) => model(bag), _ => None }), _ => None },
    };
    let held = slots.iter().map(|slot| {
        let mut one = like.clone().ok_or_else(odd)?;
        set_raw(&mut one, slot.write())?;
        Ok(Data::Props(one))
    }).collect::<Result<Vec<_>>>()?;
    let bag = bag_mut(level, place)?;
    match bag.list_mut("Slots") { Some(list) => { *list = held; Ok(()) } None if slots.is_empty() => Ok(()), None => Err(odd()) }
}

fn keep_records(level: &mut Save, forgotten: &HashSet<Guid>, new: Vec<(i64, Vec<u8>)>) -> Result<()> {
    if forgotten.is_empty() && new.is_empty() { return Ok(()) }
    let list = world_mut(level)?.list_mut("DynamicItemSaveData").ok_or_else(odd)?;
    let of = |data: &Data| match data { Data::Props(one) => raw(one).and_then(|raw| record(raw).map(|(number, rest)| (number, raw.len() - rest))), _ => None };
    list.retain(|one| !of(one).is_some_and(|(number, _)| forgotten.contains(&number)));
    for (kind, record) in new {
        // One of the same shape is in every world: the enemies have weapons.
        let size = if kind == LOADED { WEAPON_SIZE } else { ARMOR_SIZE };
        let Some(Data::Props(like)) = list.iter().find(|one| of(one).is_some_and(|(_, rest)| rest == size)).or(list.first()) else { bail!("Get one weapon in the game first: its shape is the model of the new ones.") };
        let mut one = like.clone();
        set_raw(&mut one, record)?;
        list.push(Data::Props(one));
    }
    Ok(())
}

fn change_player(level: &mut Save, uid: Guid, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let fields: Vec<(&str, &Value)> = each(changes, "fields").filter(|(key, _)| *key == "level" || *key == "unused" || key.contains(':')).collect();
    if fields.is_empty() { return Ok(()) }
    for (key, value) in people_mut(level)? {
        if key_number(key, "PlayerUId") != Some(uid) { continue }
        let Some(mut someone) = Someone::read(value) else { continue };
        if !is_player(someone.values()?) { continue }
        let values = someone.values_mut()?;
        for (key, value) in &fields {
            match key.split_once(':') {
                None if *key == "level" => {
                    let level = clamp(value, 1, LEVEL_MOST, "Level")?;
                    set_level(values, level, "experience");
                    done.push(format!("Level = {level}"));
                }
                None => {
                    let left = clamp(value, 0, POINTS_MOST.max(whole(values, "UnusedStatusPoint")), "Status points")?;
                    values.put("UnusedStatusPoint", "UInt16Property", Extra::None, Data::Number((left.min(u16::MAX.into()) as u16).to_le_bytes().to_vec()));
                    done.push(format!("Status points to spend = {left}"));
                }
                Some((list, at)) => {
                    let (name, label) = at.parse::<usize>().ok().and_then(|at| STATUS.get(at)).filter(|_| STATUS_LISTS.iter().any(|one| one.0 == list)).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
                    let Some(one) = values.structs_mut(list).find(|one| one.text("StatusName") == *name) else { bail!("{label}: this save does not have it.") };
                    let points = clamp(value, 0, STATUS_MOST.max(whole(one, "StatusPoint")), label)?;
                    put_int(one, "StatusPoint", points);
                    done.push(format!("{label} = {points}"));
                }
            }
        }
        return someone.write(value);
    }
    bail!("This player is not in the world.")
}

fn change_pals(level: &mut Save, player: &Save, uid: Guid, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let panels = changes.key("panels");
    let lines: Vec<&str> = RAISE.iter().map(|one| one.0).filter(|line| each(panels, "pals").any(|(key, value)| key == *line && on(value))).collect();
    if lines.is_empty() { return Ok(()) }
    let boxes = Boxes::of(player)?;
    let mut counts = vec![0; lines.len()];
    for (_, value) in people_mut(level)? {
        let Some(mut someone) = Someone::read(value) else { continue };
        let pal = someone.values_mut()?;
        if is_player(pal) || number(pal, "OwnerPlayerUId") != Some(uid) { continue }
        let mut changed = false;
        for (at, line) in lines.iter().enumerate().filter(|(_, line)| left(pal, line, &boxes)).collect::<Vec<_>>() {
            raise(pal, line);
            counts[at] += 1;
            changed = true;
        }
        if changed { someone.write(value)? }
    }
    for (line, count) in lines.iter().zip(counts) { if let Some((_, label, _)) = RAISE.iter().find(|one| one.0 == *line) { done.push(format!("{label}: {count} Pals")) } }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let folder = Folder::read(path)?;
    let (name, chests) = changes.key("character").text().split_once('|').map_or((changes.key("character").text(), None), |(name, storage)| (name, Some(storage)));
    let Some(world) = folder.names.iter().find(|one| *one == name).and_then(|name| part(name)).filter(|(_, part)| is_number(part)).map(|(world, _)| world) else { bail!("This player is not in the folder any more.") };
    let level_file = folder.named(world, "Level").ok_or_else(odd)?;
    let (mut player, mut level) = (open(&folder.path.join(name))?, open(&level_file)?);
    let uid = player.props.props("SaveData").and_then(|data| number(data, "PlayerUId")).ok_or_else(odd)?;
    let mut done = Vec::new();
    // (file, save): only the ones that change.
    let mut new: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    if let Some(id) = chests {
        let Some(storage) = storage::storages(&level)?.into_iter().find(|one| one.id == id) else { bail!("This storage is no longer in the save.") };
        change_items(&storage.kept, &mut level, changes, None, &mut done)?;
        let mut new = Vec::new();
        if let Some((id, now)) = storage::base_of(&storage.id).and_then(|id| Some((id, bases::place(&level, &id)?))) {
            let mut to = now;
            for (key, value) in each(changes, "fields") {
                let Some(axis) = storage::AXES.iter().position(|one| one.0 == key) else { bail!("Unknown value {key}.") };
                to[axis] = clamp(value, -bases::FARTHEST, bases::FARTHEST, storage::AXES[axis].1)? as f64;
            }
            if to != now {
                bases::move_to(&mut level, &id, to)?;
                done.push(format!("{} is now at {:.0}, {:.0}, {:.0}", storage.name, to[0], to[1], to[2]));
            }
            let wanted = each(changes.key("panels"), "copy").map(|(_, value)| value.as_i64().unwrap_or(0)).find(|at| *at > 0);
            if let Some(at) = wanted {
                let other = folder.worlds().filter(|one| *one != world).nth(at as usize - 1).ok_or_else(|| Error::new("This world is no longer in the folder."))?;
                let file = folder.named(other, "Level").ok_or_else(odd)?;
                let name = folder.players(other).next().ok_or_else(|| Error::new("Nobody plays in that world."))?;
                let player = open(&folder.path.join(name))?.props.props("SaveData").and_then(|data| number(data, "PlayerUId")).ok_or_else(odd)?;
                let mut target = open(&file)?;
                let built = bases::copy(&level, &id, &mut target, &player)?;
                done.push(format!("{} built again in {}: {built} things", storage.name, folder.title(other)));
                new.push((file, target.write()));
            }
        }
        new.push((level_file, level.write()));
        return finish(new, done);
    }
    let before = level.write();
    change_player(&mut level, uid, changes, &mut done)?;
    let money = each(changes, "fields").find(|(key, _)| *key == "money").map(|(_, value)| clamp(value, 0, MONEY_MOST, "Gold coins")).transpose()?;
    if money.is_some() || touches(changes, &["quantities", "remove", "add"]) { change_items(&carried(&player, &level)?, &mut level, changes, money, &mut done)? }
    change_pals(&mut level, &player, uid, changes, &mut done)?;
    if touches(changes, &["creatures", "copies", "release"]) {
        let mut files = pals::Files::open(&folder, name, level);
        pals::apply(&mut files, &player, uid, changes, &mut done)?;
        let changed;
        (level, changed) = files.into_changed();
        new.extend(changed);
    }
    let after = level.write();
    if after != before { new.push((level_file, after)) }
    let ticked = |id: &str| each(changes.key("panels"), "world").any(|(key, value)| key == id && on(value));
    // The player.
    let before = player.write();
    let wanted = technologies(&player);
    let data = player.props.props_mut("SaveData").ok_or_else(odd)?;
    for (key, label) in [("TechnologyPoint", "Technology points"), ("bossTechnologyPoint", "Ancient technology points")] {
        let Some((_, value)) = each(changes, "fields").find(|(one, _)| *one == key) else { continue };
        let value = clamp(value, 0, POINTS_MOST.max(whole(data, key)), label)?;
        put_int(data, key, value);
        done.push(format!("{label} = {value}"));
    }
    if ticked("technologies") {
        let mut held = names_in(data, TECHNOLOGIES);
        let Some(Data::List(list)) = data.get_mut(TECHNOLOGIES) else { bail!("Learn one technology in the game first.") };
        let start = list.len();
        list.extend(wanted.iter().filter(|name| held.insert(name.to_string())).map(|name| Data::Text((*name).into())));
        done.push(format!("{} technologies learned", list.len() - start));
    }
    for (id, map, table, what) in [("travel", TRAVEL, "fastTravel", "fast travel points"), ("notes", NOTES, "notes", "journals")] {
        if !ticked(id) { continue }
        let Some(records) = data.props_mut("RecordData") else { bail!("Play a little in this world first: it has no record yet.") };
        done.push(format!("{} {what} found", mark(records, map, &table_names(table))));
    }
    let after = player.write();
    if after != before { new.push((folder.path.join(name), after)) }
    // The rules of the world, and the map.
    let rules: Vec<(&str, &Value)> = each(changes, "fields").filter(|(key, _)| RULES.iter().any(|rule| rule.0 == *key)).collect();
    if !rules.is_empty() || ticked("penalty") {
        let file = folder.named(world, "WorldOption").ok_or_else(|| Error::new("The settings of the world are missing: change one in the game first."))?;
        let mut options = open(&file)?;
        let settings = options.props.props_mut("OptionWorldData").and_then(|data| data.props_mut("Settings")).ok_or_else(odd)?;
        for (key, value) in rules {
            let label = RULES.iter().find(|rule| rule.0 == key).map_or("", |rule| rule.1);
            let value = clamp(value, 0, RULE_MOST, label)?;
            put_float(settings, key, value as f32 / 100.0);
            done.push(format!("{label}: {value}%"));
        }
        if ticked("penalty") { put_enum(settings, "DeathPenalty", PENALTY, NO_PENALTY); done.push("Nothing lost on death".into()) }
        put_enum(settings, "Difficulty", DIFFICULTY, "EPalOptionWorldDifficulty::Custom");
        new.push((file, options.write()));
    }
    if ticked("map") {
        let file = folder.named(world, "LocalData").ok_or_else(|| Error::new("The file of the map is missing."))?;
        let mut local = open(&file)?;
        for mask in fog(&mut local) { mask.fill(0) }
        new.push((file, local.write()));
        done.push("The whole map in sight".into());
    }
    finish(new, done)
}

/// Everything opens again before anything is written.
fn finish(new: Vec<(PathBuf, Vec<u8>)>, done: Vec<String>) -> Result {
    let ready = new.into_iter().map(|(file, data)| {
        let packed = pack(&data, &files::read(&file)?)?;
        if unpack(&packed)? != data || Save::read(&data)?.write() != data { bail!("The edited save could not be checked: nothing was written."); }
        Ok((file, packed))
    }).collect::<Result<Vec<_>>>()?;
    let mut written = Vec::new();
    for (file, data) in ready { write(&file, &data)?; written.push(files::name_of(&file)) }
    Ok(json!({ "written": written, "changes": done }))
}

pub fn catalog() -> Value {
    Value::Object(items().rows().map(|(category, rows)| (category.to_string(), rows.iter().filter(|row| row[3].as_i64() != Some(EGG)).map(|row| json!({ "id": row[0], "name": row[1] })).collect())).collect())
}

#[cfg(test)]
mod tests {
    use super::super::gvas::made;
    use super::*;

    const WORLD: &str = "0123456789ABCDEF0123456789ABCDEF";
    const PLAYER: &str = "00000000000000000000000000000001";

    fn id(name: &str, number: u8) -> Props { made::props(&[made::value(name, "Guid", vec![number; 16])]) }

    fn slot(place: i64, name: &str, count: i64, record: u8) -> Props {
        let rest = [vec![0; 16], vec![record; 16], vec![0; 20]].concat();
        made::props(&[made::bytes("RawData", Slot { place, count, name: name.into(), rest }.write()), made::bytes("CustomVersionData", vec![2, 0, 0, 0])])
    }

    fn bag(slots: Vec<Props>) -> Props {
        let mut bag = made::props(&[made::list("Slots", "PalItemSlotSaveData", slots)]);
        put_int(&mut bag, "SlotNum", 6);
        bag
    }

    fn someone(values: Props) -> Props { made::props(&[made::bytes("RawData", Save::pack(&made::props(&[made::object("SaveParameter", "PalIndividualCharacterSaveParameter", values)]), &[0; 20]))]) }

    fn people() -> Vec<(Props, Props)> {
        let status = STATUS.iter().map(|(name, _)| { let mut one = made::props(&[made::text("StatusName", name)]); put_int(&mut one, "StatusPoint", 1); one }).collect();
        let mut player = made::props(&[made::text("NickName", "Lamball"), made::list("GotStatusPointList", "PalGotStatusPoint", status)]);
        put_byte(&mut player, "Level", 3);
        player.put("IsPlayer", "BoolProperty", Extra::None, Data::Bool(true));
        let pal = |number: u8, boxed: u8| {
            let kept = made::props(&[made::object("ContainerId", "PalContainerId", id("ID", boxed))]);
            let pal = made::props(&[made::text("CharacterID", "SheepBall"), made::value("OwnerPlayerUId", "Guid", vec![1; 16]), made::object("SlotId", "PalCharacterSlotId", kept), made::text("WorkerSick", "Cold")]);
            (id("InstanceId", number), someone(pal))
        };
        vec![(id("PlayerUId", 1), someone(player)), pal(20, 7), pal(21, 8), pal(22, 9)]
    }

    fn folder(name: &str) -> PathBuf {
        let folder = tests_folder(name);
        let keep = |name: &str, props: Props| std::fs::write(folder.join(name), pack(&made::save(&props), if name.ends_with("WorldOption") { &[0, 0, 0, 0, 0, 0, 0, 0, b'P', b'l', b'Z', b'1'] } else { &[] }).unwrap()).unwrap();
        let record = |name: &str, number: u8, size: usize| made::props(&[made::bytes("RawData", [vec![0; 16], vec![number; 16], text(name), vec![0; size]].concat())]);
        let bags = vec![(id("ID", 2), bag(vec![slot(0, MONEY, 5, 0), slot(1, "Wood", 10, 0), slot(2, "Head001", 1, 5)])), (id("ID", 3), bag(Vec::new()))];
        let shelf = |number: u8, pals: &[u8]| {
            let slots = pals.iter().enumerate().map(|(at, pal)| { let mut one = made::props(&[made::bytes("RawData", [[1; 16], [*pal; 16]].concat())]); put_int(&mut one, "SlotIndex", at as i64); one }).collect();
            let mut shelf = made::props(&[made::list("Slots", "PalCharacterSlotSaveData", slots)]);
            put_int(&mut shelf, "SlotNum", 3);
            (id("ID", number), shelf)
        };
        let guild = made::props(&[made::bytes("RawData", [&[4; 16][..], &text("Us"), &1u32.to_le_bytes(), &[1; 16], &[21; 16], &[9; 5]].concat())]);
        // A base with a chest that has room for two things, and one worker.
        let base = made::props(&[made::object("WorkerDirector", "Any", made::props(&[made::bytes("RawData", [vec![0; 98], vec![9; 16]].concat())]))]);
        let chest = made::props(&[made::text("MapObjectId", "ItemChest"), made::object("Model", "Any", made::props(&[made::bytes("RawData", [vec![0; 32], vec![40; 16]].concat())])), made::object("ConcreteModel", "Any", made::props(&[made::any_map("ModuleMap", vec![(Data::Text("EPalMapObjectConcreteModelModuleType::ItemContainer".into()), Data::Props(made::props(&[made::bytes("RawData", vec![6; 16])])))])]))]);
        let bags = bags.into_iter().chain([(id("ID", 6), bag(vec![slot(0, "Stone", 3, 0)]))]).collect();
        let world = made::props(&[made::map("CharacterSaveParameterMap", people()), made::map("CharacterContainerSaveData", vec![shelf(7, &[20]), shelf(8, &[21]), shelf(9, &[22])]), made::any_map("GroupSaveDataMap", vec![(Data::Bytes(vec![4; 16]), Data::Props(guild))]),
            made::any_map("BaseCampSaveData", vec![(Data::Bytes(vec![40; 16]), Data::Props(base))]), made::list("MapObjectSaveData", "PalMapObjectSaveData", vec![chest]), made::map("ItemContainerSaveData", bags), made::list("DynamicItemSaveData", "PalDynamicItemSaveData", vec![record("Head001", 5, ARMOR_SIZE), record("Handgun_NPC", 6, WEAPON_SIZE)])]);
        keep(&format!("{WORLD}.Level"), made::props(&[made::object("worldSaveData", "PalWorldSaveData", world)]));
        let held = made::props(&[made::object("CommonContainerId", "PalContainerId", id("ID", 2)), made::object("EssentialContainerId", "PalContainerId", id("ID", 3))]);
        let mut data = made::props(&[made::value("PlayerUId", "Guid", vec![1; 16]), made::object("InventoryInfo", "PalPlayerDataInventoryInfo", held), made::object("OtomoCharacterContainerId", "PalContainerId", id("ID", 7)), made::object("PalStorageContainerId", "PalContainerId", id("ID", 8)), made::object("RecordData", "PalLoggedinPlayerSaveDataRecordData", Props::default())]);
        put_names(&mut data, TECHNOLOGIES, &["Workbench"]);
        keep(&format!("{WORLD}-{PLAYER}"), made::props(&[made::object("SaveData", "PalWorldPlayerSaveData", data)]));
        keep(&format!("{WORLD}.WorldOption"), made::props(&[made::object("OptionWorldData", "PalOptionWorldSaveData", made::props(&[made::object("Settings", "PalOptionWorldSettings", Props::default())]))]));
        keep(&format!("{WORLD}.LocalData"), made::props(&[made::object("SaveData", "PalLocalPlayerData", made::props(&[made::bytes("WorldMapMaskTextureV4", vec![255; 16])]))]));
        folder
    }

    #[test]
    fn a_player_their_pals_and_their_world_change_together() {
        let folder = folder("palworld");
        let before = inspect(&folder).unwrap()["characters"][0].clone();
        assert_eq!((before["name"].text(), before["fields"][0]["value"].as_i64()), ("Lamball", Some(5)));
        let mut changes = json!({ "character": before["id"], "remove": ["0:2"], "add": [{ "id": "PalSphere", "quantity": 20 }, { "id": "AssaultRifle_Default1", "copies": 2 }, { "id": "Stone", "quantity": 7 }] });
        for preset in crate::js::list(&before["presets"]) {
            for part in ["fields", "panels", "quantities"] { for (key, value) in each(&preset["changes"], part) { changes[part][key] = value.clone() } }
        }
        changes["fields"]["level"] = 40.into();
        let done = apply(&folder, &changes).unwrap();
        assert_eq!(crate::js::list(&done["written"]).len(), 4);
        let after = inspect(&folder).unwrap()["characters"][0].clone();
        let value = |key: &str| crate::js::list(&after["fields"]).iter().find(|field| field["key"] == key).unwrap()["value"].as_i64().unwrap();
        assert_eq!((value("money"), value("level"), value("GotStatusPointList:0"), value("PlayerDamageRateDefense"), value("ExpRate")), (MONEY_MOST, 40, 50, 0, 100));
        assert!(crate::js::list(&after["panels"]).iter().flat_map(|panel| crate::js::list(&panel["entries"])).filter(|entry| entry["toggle"] == true).all(|entry| entry["value"] == 1), "{after}");
        let names: Vec<(String, i64)> = crate::js::list(&after["inventory"]).iter().map(|item| (item["id"].string(), item["quantity"].as_i64().unwrap())).collect();
        assert_eq!(names, [("Wood", 9999), ("PalSphere", 20), ("AssaultRifle_Default1", 1), ("AssaultRifle_Default1", 1), ("Stone", 7)].map(|(name, count)| (name.to_string(), count)));
        // The bag has six places, and one record for each rifle.
        assert!(apply(&folder, &json!({ "character": after["id"], "add": [{ "id": "Fiber", "quantity": 1 }] })).unwrap_err().message.contains("no free slot"));
        let level = open(&folder.join(format!("{WORLD}.Level"))).unwrap();
        assert_eq!(world_of(&level).unwrap().structs("DynamicItemSaveData").count(), 3);
    }

    /// Everything about one Pal, copies in both storages, a release, and a chest of a base.
    #[test]
    fn each_pal_and_each_chest_change_alone() {
        let folder = folder("palworld-pals");
        let empty = || { let mut pal = made::props(&[made::text("CharacterID", "None"), made::object("SlotId", "PalCharacterSlotId", made::props(&[made::object("ContainerId", "PalContainerId", id("ID", 0))]))]); put_int(&mut pal, "Level", 1); pal };
        let shelf = made::props(&[made::list("SaveParameterArray", "PalGlobalPalStorageSaveParameter", (0..2).map(|_| made::props(&[made::object("SaveParameter", "PalIndividualCharacterSaveParameter", empty()), made::object("InstanceId", "PalInstanceID", id("InstanceId", 0))])).collect())]);
        std::fs::write(folder.join("GlobalPalStorage"), pack(&made::save(&shelf), &[]).unwrap()).unwrap();
        // As the page does: the Global Palbox comes after the Pals of the player.
        let read = || {
            let all = inspect(&folder).unwrap();
            let mut characters = all["characters"].clone();
            characters[0]["creatures"]["list"].as_array_mut().unwrap().extend(crate::js::list(&all["creatures"]["global"]["list"]).iter().cloned());
            characters
        };
        let before = read();
        assert_eq!(crate::js::list(&before).iter().map(|one| one["name"].string()).collect::<Vec<_>>(), ["Lamball", "Base 1"]);
        let pals = crate::js::list(&before[0]["creatures"]["list"]);
        let at = |pals: &[Value]| pals.iter().map(|pal| format!("{}{}", pal["box"].text(), pal["slot"])).collect::<Vec<_>>();
        assert_eq!(at(pals), ["party0", "palbox0", "base10"]);
        let wanted = json!({ "nick": "Woolly", "kind": "Anubis", "level": 50, "lucky": 1, "awake": 1, "gender": 2, "stars": 4, "skin": "JetDragon_Skin001", "talents": [100, 90, 80], "souls": [20, 0, 1, 2], "trust": 1000, "skills": ["HyperBeam", "FireBall"], "passives": ["Legend", "Rare"], "work": [0, 0, 0, 0, 3, 0, 0, 1, 0, 0, 0, 0, 0], "heal": 1 });
        let changes = json!({ "character": before[0]["id"], "creatures": { pals[1]["id"].text(): wanted }, "copies": [{ "from": pals[1]["id"], "to": "palbox", "count": 2, "changes": { "nick": "Again" } }, { "from": pals[1]["id"], "to": "global" }], "release": [pals[2]["id"]] });
        let done = apply(&folder, &changes).unwrap();
        assert_eq!(crate::js::list(&done["written"]).len(), 2);
        let after = read();
        let list = crate::js::list(&after[0]["creatures"]["list"]);
        assert_eq!(at(list), ["party0", "palbox0", "palbox1", "palbox2", "global0"]);
        for (key, value) in wanted.as_object().unwrap().iter().filter(|(key, _)| *key != "heal") { for pal in [&list[1], &list[4]] { assert_eq!(&pal[key], value, "{key}"); } }
        assert_eq!((list[1]["alpha"].as_i64(), list[1]["health"].as_i64(), list[1]["learned"].clone(), list[1]["ill"].clone()), (Some(1), Some(11_468), json!(["HyperBeam", "FireBall"]), json!(false)));
        assert_eq!((list[2]["nick"].text(), list[3]["work"][4].as_i64()), ("Again", Some(3)));
        // The guild knows the two new ones, and what follows its list is still there.
        let level = open(&folder.join(format!("{WORLD}.Level"))).unwrap();
        let Some(Data::Map(groups)) = world_of(&level).unwrap().get("GroupSaveDataMap") else { panic!() };
        let Data::Props(guild) = &groups[0].1 else { panic!() };
        assert_eq!((raw(guild).unwrap().u32(23), raw(guild).unwrap().len()), (Ok(3), 27 + 96 + 5));
        // A modded level goes up to 255, and is read back as it is.
        apply(&folder, &json!({ "character": before[0]["id"], "creatures": { list[1]["id"].text(): { "level": 255 } } })).unwrap();
        assert_eq!(read()[0]["creatures"]["list"][1]["level"], 255);
        apply(&folder, &json!({ "character": before[0]["id"], "creatures": { list[1]["id"].text(): { "stars": 254, "skin": "" } } })).unwrap();
        let changed = read()[0]["creatures"]["list"][1].clone();
        assert_eq!((changed["stars"].as_i64(), changed["skin"].text()), (Some(254), ""));
        // A Pal taken from another save comes as it was.
        apply(&folder, &json!({ "character": before[0]["id"], "release": [list[4]["id"]] })).unwrap();
        apply(&folder, &json!({ "character": before[0]["id"], "copies": [{ "from": changed["raw"], "to": "global" }] })).unwrap();
        assert_eq!(read()[0]["creatures"]["list"][4]["nick"], "Woolly");
        // One place was left: the box is full now.
        assert!(apply(&folder, &json!({ "character": before[0]["id"], "copies": [{ "from": list[1]["id"], "to": "palbox" }] })).unwrap_err().message.contains("full"));
        for wrong in [json!({ "passives": ["Nothing"] }), json!({ "kind": "Nobody" }), json!({ "level": 900 })] { assert!(apply(&folder, &json!({ "character": before[0]["id"], "creatures": { list[1]["id"].text(): wrong } })).is_err()); }
        // The chest of the base.
        apply(&folder, &json!({ "character": before[1]["id"], "quantities": { "0:0": 90 }, "add": [{ "id": "Wood", "quantity": 40 }] })).unwrap();
        let chest = read()[1]["inventory"].clone();
        assert_eq!(crate::js::list(&chest).iter().map(|item| (item["id"].string(), item["quantity"].as_i64().unwrap(), item["note"].string())).collect::<Vec<_>>(), [("Stone".to_string(), 90, "Wooden Chest 1".to_string()), ("Wood".to_string(), 40, "Wooden Chest 1".to_string())]);
    }
}
