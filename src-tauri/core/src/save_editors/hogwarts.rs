//! Hogwarts Legacy (PS4 and PS5).
//!
//! `ue4savegame.ps5.sav` is an Unreal save that holds two SQLite databases
//! packed with Kraken: the save itself (RawDatabaseImage), and the one the game
//! goes back to after a mission that cannot be saved. Only the first is changed.
//! The layout follows the notes of kream0/hl-fig-fix, topche-katt/hlsavetool
//! and falker47/HogwartsLegacy-SaveEditor, and was checked on real saves.
use super::common::*;
use crate::error::{Error, Result};
use crate::js::{list, merge, Js};
use crate::{bail, files, kraken};
use rusqlite::{params, Connection, OptionalExtension, Params};
use serde_json::{json, Map, Value};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const NAME: &[u8] = b"RawDatabaseImage\0\x0e\0\0\0ArrayProperty\0";
const KIND: &[u8] = b"\x0d\0\0\0ByteProperty\0\0";
const TAG: u64 = 0x9e2a_83c1;
const BIGGEST: usize = 256 << 20;

/// The experience each level starts at.
const LEVELS: [i64; 40] = [
    0, 500, 1030, 1595, 2195, 2835, 3515, 4240, 5015, 5840, 6715, 7650, 8650, 9700, 10825, 12025, 13300, 14660, 16110, 17650, 19290, 21035, 22885, 24865, 26965, 29205, 31590,
    34130, 36830, 39710, 42750, 46000, 49500, 53000, 56500, 60000, 63500, 67000, 70500, 74000,
];
/// The first level that gives a talent point.
const TALENTS_FROM: i64 = 5;
const HOUSES: [&str; 4] = ["Gryffindor", "Hufflepuff", "Ravenclaw", "Slytherin"];
const SLOTS: [(&str, &str); 6] = [("HAND", "Gloves"), ("FACE", "Glasses or mask"), ("HEAD", "Hat"), ("NECK", "Scarf"), ("BACK", "Cloak"), ("OUTFIT", "Outfit")];
const GOD: i64 = 9999;
const FOCUS: i64 = 400;
const STACK: i64 = 999;
const MONEY: i64 = 99_999_999;
const OPEN: i64 = 9;
const FOUND: i64 = 11;
const RESOURCES: &str = "ResourceInventory";
const WHEEL: &str = "SanctuaryWheel";
const HEALTH: &str = "HealthPotionStorage";
const BAG: &str = "ActorBackpack";
const BROOMS: &str = "BroomStorage";
/// (counter, trophy, how many it takes, what is left to do)
const COUNTERS: [(&str, &str, i64, &str); 2] = [("PFA_41", "The Ends Petrify the Means", 50, "defeat one more enemy with Petrificus Totalus"), ("PFA_37", "Merlin's Beard!", 95, "complete one more Merlin Trial")];
const POTIONS: [&str; 6] = ["WoundCleaning", "Edurus", "Maxima", "AMFillPotion", "AutoDamagePotion", "InvisibilityPotion"];
const PLANTS: [&str; 8] = ["Dittany", "Fluxweed", "Mallowsweet", "Knotgrass", "Shrivelfig", "Mandrake", "ChompingCabbage", "VenomousTentacula"];
const BEASTS: [&str; 12] = ["Puffskein", "Jobberknoll", "Mooncalf", "Niffler", "Kneazle", "Diricawl", "Fwooper", "GiantPurpleToad", "Hippogriff", "Thestral", "Graphorn", "Unicorn"];
/// (collection of the game, name, note)
const COLLECTIONS: [(&str, &str, &str); 6] = [
    ("Exploration", "Every Revelio page", "The field guide pages that Revelio finds."), ("pages", "Every other field guide page", "Flying pages, moth frames, braziers and statues: they are taken where they stand."),
    ("Traits", "Every trait", "All the traits for your gear, up to level III."), ("Conjurations", "Every conjuration", "Everything the Room of Requirement can hold."),
    ("Gear", "Every appearance", "The look of every legendary piece of gear."), ("WandStyle", "Every wand handle", ""),
];

fn world() -> &'static Value {
    static WORLD: OnceLock<Value> = OnceLock::new();
    WORLD.get_or_init(|| serde_json::from_str(crate::data::text("save-editors/hogwarts-legacy/world.json")).expect("the data of the editor is valid"))
}

fn known(part: &str) -> &'static [Value] {
    list(&world()[part])
}

// ---- The file ----

struct Save { data: Vec<u8>, image: Range<usize>, base: Connection }

fn broken() -> Error {
    Error::new("This is not a decrypted Hogwarts Legacy save.")
}

fn long(data: &[u8], at: usize) -> Result<usize> {
    data.at::<8>(at).map(|bytes| u64::from_le_bytes(bytes) as usize)
}

/// The place of the packed database, after its length.
fn image(data: &[u8]) -> Result<Range<usize>> {
    let name = find(data, NAME, 0).ok_or_else(broken)?;
    let kind = name + NAME.len() + 8;
    if data.get(kind..kind + KIND.len()) != Some(KIND) { return Err(broken()); }
    let start = kind + KIND.len() + 4;
    let size = u32::from_le_bytes(data.at(start - 4)?) as usize;
    if size + 4 != long(data, name + NAME.len())? || start + size > data.len() { return Err(broken()); }
    Ok(start..start + size)
}

fn unpacked(image: &[u8]) -> Result<Vec<u8>> {
    if long(image, 0)? as u64 != TAG {
        // The first versions of the game did not pack it.
        return Ok(image.to_vec());
    }
    let mut reader = oozextract::Extractor::new();
    let (mut at, mut out) = (0, Vec::new());
    while at < image.len() {
        let (part, whole) = (long(image, at + 8)?, long(image, at + 24)?);
        if long(image, at)? as u64 != TAG || part == 0 || whole > BIGGEST || out.len() + whole > BIGGEST { return Err(broken()); }
        let mut sizes = at + 32;
        at = sizes + whole.div_ceil(part) * 16;
        let end = out.len() + whole;
        while out.len() < end {
            let (packed, size) = (long(image, sizes)?, long(image, sizes + 8)?);
            sizes += 16;
            let from = out.len();
            if size == 0 || from + size > end { return Err(broken()); }
            let block = at.checked_add(packed).and_then(|to| image.get(at..to)).ok_or_else(broken)?;
            out.resize(from + size, 0);
            if reader.read_from_slice(block, &mut out[from..]).ok() != Some(size) { return Err(broken()); }
            at += packed;
        }
    }
    Ok(out)
}

fn packed(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for part in raw.chunks(kraken::CHUNK) {
        let block = kraken::pack(part);
        for value in [TAG, kraken::CHUNK as u64, block.len() as u64, part.len() as u64, block.len() as u64, part.len() as u64] { out.extend(value.to_le_bytes()); }
        out.extend(block);
    }
    out
}

fn open(path: &Path) -> Result<Save> {
    let data = files::read(path)?;
    let image = image(&data)?;
    let raw = unpacked(&data[image.clone()])?;
    let size = i32::from_le_bytes(raw.at(4)?) as usize;
    let text = raw.get(8..8 + size).filter(|text| text.starts_with(b"SQLite format 3\0")).ok_or_else(broken)?;
    let mut base = Connection::open_in_memory()?;
    base.deserialize_read_exact("main", text, size, false)?;
    if !has(&base, "SELECT 1 FROM MiscDataDynamic WHERE DataName = 'ExperiencePoints'", [])? { return Err(broken()); }
    Ok(Save { data, image, base })
}

impl Save {
    /// The whole file again, with the length of what changed.
    fn bytes(&self) -> Result<Vec<u8>> {
        let text = self.base.serialize("main")?;
        let mut raw = (text.len() as i32 + 4).to_le_bytes().to_vec();
        raw.extend((text.len() as i32).to_le_bytes());
        raw.extend(text.iter());
        let part = packed(&raw);
        if unpacked(&part)? != raw { bail!("The edited save could not be checked: nothing was written."); }
        let sizes = self.image.start - 4 - KIND.len() - 8;
        let mut out = self.data[..sizes].to_vec();
        out.extend((part.len() as u64 + 4).to_le_bytes());
        out.extend(KIND);
        out.extend((part.len() as u32).to_le_bytes());
        out.extend(part);
        out.extend(&self.data[self.image.end..]);
        Ok(out)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Error::new(format!("The database of this save cannot be read: {error}"))
    }
}

// ---- The database ----

fn has(base: &Connection, sql: &str, values: impl Params) -> Result<bool> {
    Ok(base.prepare_cached(sql)?.exists(values)?)
}

fn number(base: &Connection, sql: &str, values: impl Params) -> Result<i64> {
    Ok(base.prepare_cached(sql)?.query_row(values, |row| row.get(0)).optional()?.unwrap_or(0))
}

fn texts(base: &Connection, sql: &str, values: impl Params) -> Result<Vec<String>> {
    Ok(base.prepare_cached(sql)?.query_map(values, |row| row.get(0))?.collect::<rusqlite::Result<_>>()?)
}

fn value_of(base: &Connection, owner: &str, name: &str) -> Result<Option<String>> {
    Ok(base.query_row("SELECT DataValue FROM MiscDataDynamic WHERE DataOwner = ?1 AND DataName = ?2", [owner, name], |row| row.get(0)).optional()?)
}

fn whole(base: &Connection, owner: &str, name: &str) -> Result<Option<i64>> {
    Ok(value_of(base, owner, name)?.and_then(|text| text.trim().parse::<f64>().ok()).map(|value| value as i64))
}

fn set_value(base: &Connection, owner: &str, name: &str, value: &str) -> Result<()> {
    base.execute("INSERT INTO MiscDataDynamic (DataOwner, DataName, DataValue) VALUES (?1, ?2, ?3) ON CONFLICT (DataOwner, DataName) DO UPDATE SET DataValue = excluded.DataValue", [owner, name, value])?;
    Ok(())
}

fn unlock(base: &Connection, id: &str) -> Result<()> {
    base.execute("INSERT INTO LocksDynamic (LockID, ELockState) VALUES (?1, 0) ON CONFLICT (LockID) DO UPDATE SET ELockState = 0", [id])?;
    Ok(())
}

fn unlocked(base: &Connection, id: &str) -> Result<bool> {
    has(base, "SELECT 1 FROM LocksDynamic WHERE LockID = ?1 AND ELockState = 0", [id])
}

/// The time the game gave to what was picked up last.
fn now(base: &Connection) -> Result<i64> {
    number(base, "SELECT MAX(UpdateTime) FROM CollectionDynamic", [])
}

/// Puts one thing in a bag: in an empty slot, or in a new one.
fn put(base: &Connection, holder: &str, id: &str, count: i64) -> Result<()> {
    let free: Option<i64> = base.query_row("SELECT SlotNumber FROM InventoryDynamic WHERE CharacterID = 'Player0' AND HolderID = ?1 AND ItemID IS NULL ORDER BY SlotNumber LIMIT 1", [holder], |row| row.get(0)).optional()?;
    let slot = match free {
        Some(slot) => slot,
        None if holder == BROOMS => bail!("No room for another broom: remove one first."),
        None => number(base, "SELECT COALESCE(MAX(SlotNumber), -1) + 1 FROM InventoryDynamic WHERE CharacterID = 'Player0' AND HolderID = ?1", [holder])?,
    };
    base.execute("INSERT OR REPLACE INTO InventoryDynamic (CharacterID, HolderID, SlotNumber, ItemID, Variation, Count, UpdateTime) VALUES ('Player0', ?1, ?2, ?3, NULL, ?4, ?5)", params![holder, slot, id, count, now(base)?])?;
    Ok(())
}

/// A recipe, as when its chest was opened.
fn learn(base: &Connection, recipe: &str) -> Result<()> {
    if !has(base, "SELECT 1 FROM InventoryDynamic WHERE CharacterID = 'Player0' AND HolderID = 'RecipeInventory' AND ItemID = ?1", [recipe])? {
        put(base, "RecipeInventory", recipe, 1)?;
    }
    if !has(base, "SELECT 1 FROM LootItemsDynamic WHERE ItemID = ?1", [recipe])? {
        base.execute("INSERT INTO LootItemsDynamic (ItemID, Looted, ItemRandomWeight, ItemAdjustedWeight, Variation) VALUES (?1, 1, 0, 0, NULL)", [recipe])?;
    }
    Ok(())
}

// ---- Reading the character ----

fn level_of(experience: i64) -> i64 {
    LEVELS.iter().filter(|start| experience >= **start).count().max(1) as i64
}

fn money(base: &Connection) -> Result<i64> {
    number(base, "SELECT Count FROM InventoryDynamic WHERE CharacterID = 'Player0' AND HolderID = ?1 AND ItemID = 'Knuts'", [RESOURCES])
}

fn fields(base: &Connection) -> Result<Vec<Value>> {
    let experience = whole(base, "ExperienceManager", "ExperiencePoints")?.unwrap_or(0);
    let points = whole(base, "Player0", "PerkPoints")?.unwrap_or(0);
    let mut found = vec![
        noted(field("Level", level_of(experience), "Character", 1, 40), "Sets the experience of this level, and gives its talent points."), field("Experience", experience, "Character", 0, LEVELS[39].max(experience)),
        noted(field("Talent points", points, "Character", 0, 48.max(points)), "Points left to spend. There are 48 talents, and the game gives 36 points."), field("Galleons", money(base)?, "Character", 0, MONEY),
    ];
    if let Some(focus) = whole(base, "Player", "Focus")? {
        found.push(noted(field("Ancient Magic", focus, "Character", 0, FOCUS.max(focus)), "What fills the bars of Ancient Magic. 400 is what a complete meter holds late in the game."));
    }
    if let Some(slots) = whole(base, "Player0", "BaseInventoryCapacity")? {
        found.push(noted(field("Gear slots", slots, "Character", 1, 100.max(slots)), "The base of your gear bag: the Merlin Trials add more."));
    }
    Ok(found)
}

struct Piece { slot: &'static str, name: &'static str, id: String, variation: String, offence: i64, defence: i64, cooldown: i64, trait_: Option<String> }

fn worn_gear(base: &Connection) -> Result<Vec<Piece>> {
    let mut found = Vec::new();
    for (slot, name) in SLOTS {
        let piece = base.query_row("SELECT g.GearID, g.GearVariation, g.OffenseStat, g.DefenseStat, g.CooldownStat, g.GeneralAbility1 FROM EquippedGearDynamic e JOIN GearItemsDynamic g ON g.GearID = e.GearID AND g.GearVariation = e.GearVariation WHERE e.ActorID = 'Player0' AND e.SlotID = ?1", [slot], |row| {
            let count = |index: usize| row.get::<_, Option<i64>>(index).map(Option::unwrap_or_default);
            Ok(Piece { slot, name, id: row.get(0)?, variation: row.get(1)?, offence: count(2)?, defence: count(3)?, cooldown: count(4)?, trait_: row.get(5)? })
        }).optional()?;
        found.extend(piece);
    }
    Ok(found)
}

/// "Back_068_Legendary" is "Cloak 68 (legendary)".
fn gear_name(id: &str) -> String {
    let mut parts = id.split('_');
    let kind = parts.next().unwrap_or(id);
    let name = SLOTS.iter().find(|(slot, _)| slot.eq_ignore_ascii_case(kind)).map_or(kind, |(_, name)| name);
    match (parts.next(), parts.next()) {
        (Some(number), Some(rarity)) => format!("{name} {} ({})", number.trim_start_matches('0'), rarity.to_lowercase()),
        _ => id.replace('_', " "),
    }
}

fn item_of(id: &str) -> Option<(&'static str, &'static Value)> {
    world()["items"].as_object()?.iter().find_map(|(category, rows)| list(rows).iter().find(|row| row[0].text().eq_ignore_ascii_case(id)).map(|row| (category.as_str(), row)))
}

fn holder_of(category: &str, id: &str) -> &'static str {
    match category { "Potions" if id == "WoundCleaning" => HEALTH, "Potions" | "Combat plants" => WHEEL, "Brooms" => BROOMS, _ => RESOURCES }
}

fn inventory(base: &Connection) -> Result<Vec<Value>> {
    let mut rows = base.prepare("SELECT i.HolderID, i.SlotNumber, i.ItemID, i.Count, EXISTS (SELECT 1 FROM EquippedGearDynamic e WHERE e.ActorID = 'Player0' AND e.GearID = i.ItemID AND e.GearVariation = i.Variation)
        FROM InventoryDynamic i WHERE i.CharacterID = 'Player0' AND i.ItemID IS NOT NULL AND i.ItemID <> 'Knuts' AND i.HolderID IN (?1, ?2, ?3, ?4, ?5) ORDER BY i.HolderID, i.SlotNumber")?;
    let found = rows.query_map([RESOURCES, WHEEL, HEALTH, BAG, BROOMS], |row| {
        let (holder, slot, id, count, on): (String, i64, String, i64, bool) = (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?);
        let reference = format!("{holder}:{slot}");
        if holder == BAG {
            let mut item = json!({ "ref": reference, "id": id, "name": gear_name(&id), "category": "Gear", "quantity": 1, "max": 1, "editable": false, "removable": false });
            if on { item = merge(&item, json!({ "worn": true, "note": "Worn" })); }
            return Ok(item);
        }
        let (category, name) = item_of(&id).map_or_else(|| ("Materials", id.replace("_Byproduct", "").replace('_', " ")), |(category, row)| (category, row[1].string()));
        let many = holder != BROOMS;
        Ok(json!({ "ref": reference, "id": id, "name": name, "category": category, "quantity": count, "max": if many { STACK.max(count) } else { 1 }, "editable": many, "stack": many, "removable": true }))
    })?.collect::<rusqlite::Result<_>>()?;
    Ok(found)
}

fn house(base: &Connection) -> Result<String> {
    Ok(value_of(base, "Player", "HouseID")?.unwrap_or_default())
}

/// The common rooms of the other houses never open.
fn flames(house: &str) -> impl Iterator<Item = &'static Value> + '_ {
    known("floo").iter().filter(move |flame| flame[0].text().strip_prefix("FT_HW_").and_then(|name| name.strip_suffix("CommonRoom")).is_none_or(|other| other.eq_ignore_ascii_case(house)))
}

fn flame_state(base: &Connection, id: &str) -> Result<i64> {
    number(base, "SELECT State FROM MapLocationDataDynamic WHERE MapLocationID = ?1", [id])
}

fn places() -> impl Iterator<Item = &'static Value> {
    known("floo").iter().filter(|flame| flame[3].is_number())
}

fn outside(base: &Connection) -> Result<bool> {
    Ok(value_of(base, "Player", "World")?.is_some_and(|world| world.eq_ignore_ascii_case("Overland")))
}

/// How many things of a collection are left to find.
fn missing(base: &Connection, name: &str) -> Result<i64> {
    if name == "pages" {
        let mut count = 0;
        for page in known("pages") { count += i64::from(page_left(base, page)?); }
        return Ok(count);
    }
    number(base, "SELECT COUNT(DISTINCT c.ItemID) FROM CollectionDynamic c WHERE c.CategoryID = ?1 AND NOT EXISTS (SELECT 1 FROM CollectionDynamic o WHERE o.CategoryID = ?1 AND o.ItemID = c.ItemID AND o.ItemState = 'Obtained')", [name])
}

/// A page that the map already knows and that was not taken.
fn page_left(base: &Connection, page: &Value) -> Result<bool> {
    has(base, "SELECT 1 FROM MapLocationDataDynamic WHERE MapLocationID = ?1 AND State <> 11", [page[1].text()])
}

struct Trophy { id: &'static str, key: &'static str, name: &'static str, all: Vec<&'static str>, left: &'static str }

/// The trophies that want one of each: everything is ticked but the last.
fn one_of_each() -> [Trophy; 4] {
    [
        Trophy { id: "PFA_27", key: "potions", name: "Going Through the Potions", all: POTIONS.to_vec(), left: "brew the potion that is left" },
        Trophy { id: "PFA_28", key: "plants", name: "Put Down Roots", all: PLANTS.to_vec(), left: "grow the plant that is left" },
        Trophy { id: "PFA_26", key: "beasts", name: "The Nature of the Beast", all: BEASTS.to_vec(), left: "breed the beast that is left" },
        Trophy { id: "PFA_43", key: "enemies", name: "Finishing Touches", all: known("enemies").iter().map(|enemy| enemy[0].text()).collect(), left: "use Ancient Magic on the enemy that is left" },
    ]
}

fn complete(base: &Connection, id: &str) -> Result<bool> {
    has(base, "SELECT 1 FROM AchievementDynamic WHERE AchievementID = ?1 AND IsComplete <> 0", [id])
}

fn done_of(base: &Connection, id: &str) -> Result<Vec<String>> {
    let text: Option<Option<String>> = base.query_row("SELECT OneOfEach FROM AchievementDynamic WHERE AchievementID = ?1", [id], |row| row.get(0)).optional()?;
    Ok(text.flatten().unwrap_or_default().split(',').filter(|name| !name.is_empty()).map(str::to_owned).collect())
}

fn still(all: &[&'static str], done: &[String]) -> Vec<&'static str> {
    all.iter().copied().filter(|name| !done.iter().any(|one| one.eq_ignore_ascii_case(name))).collect()
}

/// "GiantPurpleToad" is "Giant Purple Toad".
fn spaced(id: &str) -> String {
    if let Some(row) = known("enemies").iter().find(|row| row[0] == id) { return row[1].string(); }
    if let Some((_, row)) = item_of(id) { return row[1].string(); }
    let mut text = String::new();
    for (at, letter) in id.char_indices() {
        if at > 0 && letter.is_uppercase() { text.push(' '); }
        text.push(letter);
    }
    text
}

fn counted(base: &Connection, id: &str) -> Result<i64> {
    number(base, "SELECT Instances FROM AchievementDynamic WHERE AchievementID = ?1", [id])
}

fn panels(base: &Connection) -> Result<Vec<Value>> {
    let house = house(base)?;
    let mut found = Vec::new();
    let mut lines = Vec::new();
    let traits: Vec<&str> = std::iter::once("None").chain(known("traits").iter().map(|row| row[1].text())).collect();
    for piece in worn_gear(base)? {
        let Piece { slot, name, id, offence, defence, cooldown, .. } = &piece;
        lines.push(noted(entry(format!("{slot}:offence"), &format!("{name}: offence"), *offence, 0, GOD.max(*offence)), &gear_name(id)));
        lines.push(entry(format!("{slot}:defence"), &format!("{name}: defence"), *defence, 0, GOD.max(*defence)));
        lines.push(noted(entry(format!("{slot}:cooldown"), &format!("{name}: cooldown"), *cooldown, 0, 100.max(*cooldown)), "Not tested in the game: every piece has this number, and the game leaves it at 0."));
        let now = piece.trait_.as_deref().map_or(Some(0), |one| known("traits").iter().position(|row| row[0].text().eq_ignore_ascii_case(one)).map(|at| at + 1));
        lines.push(choice(format!("{slot}:trait"), &format!("{name}: trait"), now, &traits));
    }
    if !lines.is_empty() { found.push(panel("gear", "Gear you wear", lines, "Offence raises the damage of your spells, defence lowers the damage you take.")); }
    if outside(base)? {
        let names: Vec<String> = std::iter::once("Stay here".into()).chain(places().map(|flame| format!("{}: {}", flame[2].text(), flame[1].text()))).collect();
        found.push(panel("teleport", "Teleport", vec![choice("place", "Start the game at", Some(0), &names.iter().map(String::as_str).collect::<Vec<_>>())], "You load the save next to this Floo Flame, even if it is not open yet."));
    }
    let mut lines = Vec::new();
    for flame in flames(&house) { lines.push(toggle(flame[0].text(), &format!("{}: {}", flame[2].text(), flame[1].text()), flame_state(base, flame[0].text())? == OPEN)); }
    found.push(panel("floo", "Floo Flames", lines, "An open flame can be used for fast travel."));
    let mut lines = Vec::new();
    for spell in known("spells") { lines.push(toggle(spell[0].text(), spell[1].text(), unlocked(base, spell[0].text())?)); }
    found.push(panel("spells", "Spells", lines, "A spell learned here is still taught by its lesson: do not skip the main missions."));
    let mut lines = Vec::new();
    for talent in known("talents") { lines.push(toggle(talent[0].text(), &format!("{}: {}", talent[2].text(), talent[1].text()), has(base, "SELECT 1 FROM PerkDynamic WHERE PerkID = ?1", [talent[0].text()])?)); }
    found.push(panel("talents", "Talents", lines, ""));
    let mut lines = Vec::new();
    for (name, label, note) in COLLECTIONS {
        let left = missing(base, name)?;
        lines.push(noted(toggle(name, label, left == 0), &if left == 0 { note.into() } else { format!("{left} left. {note}") }));
    }
    found.push(panel("collections", "Collections", lines, "What is found stays found: a collection cannot be emptied here."));
    let mut lines = Vec::new();
    for (id, name, goal, how) in COUNTERS {
        if complete(base, id)? { continue }
        let now = counted(base, id)?;
        lines.push(noted(entry(id, name, now, 0, (goal - 1).max(now)), &format!("{goal} needed: put {} and {how}.", goal - 1)));
    }
    for trophy in one_of_each() {
        if complete(base, trophy.id)? { continue }
        let left = still(&trophy.all, &done_of(base, trophy.id)?);
        let last = left.last().map(|name| spaced(name)).unwrap_or_default();
        lines.push(noted(toggle(trophy.key, &format!("{}: all but one", trophy.name), left.len() < 2), &format!("Then {}: {last}.", trophy.left)));
    }
    if !lines.is_empty() { found.push(panel("trophies", "Trophy counters", lines, "The trophy comes with the last action, done in the game.")); }
    found.push(panel("character", "House and curses", vec![
        noted(choice("house", "House", HOUSES.iter().position(|name| name.eq_ignore_ascii_case(&house)), &HOUSES), "The menu of the game shows the old house until you save again."),
        toggle("curses", "Avada Kedavra and Imperio ready", !has(base, "SELECT 1 FROM MiscDataDynamic WHERE DataOwner = 'Player' AND DataName IN ('AvadaKedavraCooldown', 'ImperiusCooldown') AND CAST(DataValue AS REAL) > 0", [])?),
    ], ""));
    Ok(found)
}

fn presets(base: &Connection, items: &[Value], fields: &[Value], panels: &[Value]) -> Result<Vec<Value>> {
    let mut found = Vec::new();
    let value = |key: &str| fields.iter().find(|field| field["key"] == key).and_then(|field| field["value"].as_i64());
    let entries = |id: &'static str| panels.iter().filter(move |panel| panel["id"] == id).flat_map(|panel| list(&panel["entries"]));
    let gear = |end: &str, most: i64| -> Map<String, Value> { entries("gear").filter(|entry| entry["key"].text().ends_with(end) && entry["value"].as_i64() < Some(most)).map(|entry| (entry["key"].string(), most.into())).collect() };
    let off = |id: &'static str| -> Map<String, Value> { entries(id).filter(|entry| entry["value"] == 0).map(|entry| (entry["key"].string(), 1.into())).collect() };
    let mut add = |id: &str, name: &str, icon: &str, note: &str, part: &str, changes: Map<String, Value>| if !changes.is_empty() {
        found.push(preset(id, name, icon, note, if part == "fields" { json!({ "fields": changes }) } else { json!({ "panels": { part: changes } }) }));
    };
    let number = |key: &str, most: i64| -> Map<String, Value> { value(key).filter(|now| *now < most).map(|_| (key.to_owned(), most.into())).into_iter().collect() };
    add("god", "God mode", "shield", "Defence 9999 on every piece of gear you wear. Keep it on.", "gear", gear(":defence", GOD));
    add("power", "One-hit spells", "sword", "Offence 9999 on every piece of gear you wear.", "gear", gear(":offence", GOD));
    add("cooldown", "No cooldown (experimental)", "star", "The cooldown number of every piece of gear at 100. Not tested in the game yet: it may change nothing.", "gear", gear(":cooldown", 100));
    add("magic", "Full Ancient Magic", "soul", "Every bar of Ancient Magic is full when you load the save.", "fields", number("Ancient Magic", FOCUS));
    add("money", "Millions of Galleons", "coin", "99,999,999 Galleons.", "fields", number("Galleons", MONEY));
    add("level", "Level 40", "star", "The highest level, with its talent points.", "fields", number("Level", 40));
    let (spells, talents) = (off("spells"), off("talents"));
    add("spells", "Every spell", "soul", "The Unforgivable Curses and Alohomora III too.", "spells", spells);
    add("talents", "Every talent", "star", "All 48 of them: the game gives points for 36.", "talents", talents);
    let floo = off("floo");
    add("floo", "Every Floo Flame", "map", "Fast travel to the whole world.", "floo", floo.clone());
    add("collections", "Every collection", "bag", "Field guide pages, traits, conjurations, appearances and wand handles.", "collections", off("collections"));
    let quantities: Map<String, Value> = items.iter().filter(|item| item["stack"] == true && item["quantity"].as_i64() < item["max"].as_i64()).map(|item| (item["ref"].string(), item["max"].clone())).collect();
    if !quantities.is_empty() { found.push(preset("stacks", "999 of every item", "bag", "Potions, combat plants, ingredients and materials you already have.", json!({ "quantities": quantities }))); }
    let lacking: Vec<Value> = catalog().as_object().into_iter().flatten().filter(|(category, _)| *category != "Brooms")
        .flat_map(|(category, rows)| list(rows).iter().filter(|row| !items.iter().any(|item| item["id"] == row["id"])).map(move |row| merge(row, json!({ "category": category, "quantity": STACK })))).collect();
    if !lacking.is_empty() { found.push(preset("items", "Every potion and material", "potion", "Adds 999 of each one you do not have.", json!({ "add": lacking }))); }
    // ---- Trophies ----
    if level_of(value("Experience").unwrap_or(0)) < 40 {
        found.push(preset("trophy-level", "A Forte for Achievement", "trophy", "10 points before level 40: anything that gives experience brings the trophy.", json!({ "fields": { "Experience": LEVELS[39] - 10 } })));
    }
    if floo.len() > 1 && !complete(base, "PFA_34")? {
        let last = floo.keys().next_back().cloned().unwrap_or_default();
        let name = known("floo").iter().find(|flame| flame[0] == last.as_str()).map(|flame| flame[1].string()).unwrap_or_default();
        let most: Map<String, Value> = floo.into_iter().filter(|(id, _)| *id != last).collect();
        found.push(preset("trophy-floo", "Floo Around the World", "trophy", &format!("Every flame but one: open {name} yourself."), json!({ "panels": { "floo": most } })));
    }
    let learned = self::number(base, "SELECT COUNT(*) FROM PerkDynamic", [])?;
    if learned + value("Talent points").unwrap_or(0) < 36 && !complete(base, "PFA_31")? {
        found.push(preset("trophy-talents", "Savvy Spender", "trophy", "The points you lack for 36 talents: spend them all in the game.", json!({ "fields": { "Talent points": 36 - learned } })));
    }
    for (id, name, goal, how) in COUNTERS {
        if entries("trophies").any(|entry| entry["key"] == id && entry["value"].as_i64() < Some(goal - 1)) {
            found.push(preset(&format!("trophy-{id}"), name, "trophy", &format!("{} of {goal} counted: {how}.", goal - 1), json!({ "panels": { "trophies": { id: goal - 1 } } })));
        }
    }
    for trophy in one_of_each() {
        if let Some(entry) = entries("trophies").find(|entry| entry["key"] == trophy.key && entry["value"] == 0) {
            found.push(preset(&format!("trophy-{}", trophy.key), trophy.name, "trophy", entry["note"].text(), json!({ "panels": { "trophies": { trophy.key: 1 } } })));
        }
    }
    Ok(found)
}

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    name.starts_with("ue4savegame") && name.ends_with(".sav")
}

pub fn save_files(path: &Path) -> Result<Vec<PathBuf>> {
    saves_under(path, &is_save, "No ue4savegame file here: choose the decrypted save of the game.")
}

/// Two slots have the same file name: the folder tells them apart.
fn name_in(root: &Path, file: &Path) -> String {
    file.strip_prefix(root).ok().filter(|name| !name.as_os_str().is_empty()).map_or_else(|| files::name_of(file), |name| name.to_string_lossy().replace('\\', "/"))
}

pub fn inspect(path: &Path) -> Result {
    let (mut characters, mut failed) = (Vec::new(), None);
    for file in save_files(path)? {
        let save = match open(&file) { Ok(save) => save, Err(error) => { failed.get_or_insert(error); continue } };
        let base = &save.base;
        let (fields, items, panels) = (fields(base)?, inventory(base)?, panels(base)?);
        let presets = presets(base, &items, &fields, &panels)?;
        let id = name_in(path, &file);
        let named = [value_of(base, "Player", "PlayerFirstName")?, value_of(base, "Player", "PlayerLastName")?].into_iter().flatten().collect::<Vec<_>>().join(" ");
        let house = house(base)?;
        let open = flames(&house).map(|flame| flame_state(base, flame[0].text())).collect::<Result<Vec<_>>>()?.into_iter().filter(|state| *state == OPEN).count();
        characters.push(json!({ "id": id, "file": id, "name": if named.trim().is_empty() { "Student".into() } else { named }, "place": house, "fields": fields, "inventory": items,
            "canAdd": world()["items"].as_object().map(|items| items.keys().collect::<Vec<_>>()), "separateCopies": ["Brooms"], "panels": panels, "panelsName": "Magic, map and trophies", "groups": [], "presets": presets,
            "about": [["House", house], ["Floo Flames", format!("{open} / {}", flames(&house).count())]], "warnings": [] }));
    }
    if characters.is_empty() {
        return Err(failed.unwrap_or_else(broken));
    }
    Ok(json!({ "editor": "hogwarts-legacy", "characters": characters }))
}

// ---- Changes ----

fn change_fields(base: &Connection, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let shown = fields(base)?;
    let mut wanted: Vec<_> = each(changes, "fields").collect();
    // The level first: the other numbers have the last word.
    wanted.sort_by_key(|(key, _)| *key != "Level");
    for (key, value) in wanted {
        let Some(field) = shown.iter().find(|field| field["key"] == key) else { bail!("Unknown value {key}.") };
        let value = clamp(value, field["min"].as_i64().unwrap_or(0), field["max"].as_i64().unwrap_or(MONEY), key)?;
        match key {
            "Level" => {
                set_value(base, "ExperienceManager", "ExperiencePoints", &LEVELS[value as usize - 1].to_string())?;
                let learned = number(base, "SELECT COUNT(*) FROM PerkDynamic", [])?;
                let points = (value - TALENTS_FROM + 1 - learned).max(whole(base, "Player0", "PerkPoints")?.unwrap_or(0));
                set_value(base, "Player0", "PerkPoints", &points.to_string())?;
            }
            "Experience" => set_value(base, "ExperienceManager", "ExperiencePoints", &value.to_string())?,
            "Talent points" => set_value(base, "Player0", "PerkPoints", &value.to_string())?,
            "Ancient Magic" => set_value(base, "Player", "Focus", &format!("{value}.0"))?,
            "Gear slots" => set_value(base, "Player0", "BaseInventoryCapacity", &value.to_string())?,
            _ => if base.execute("UPDATE InventoryDynamic SET Count = ?1 WHERE CharacterID = 'Player0' AND HolderID = ?2 AND ItemID = 'Knuts'", params![value, RESOURCES])? == 0 { put(base, RESOURCES, "Knuts", value)?; },
        }
        done.push(format!("{key}: {value}"));
    }
    Ok(())
}

fn change_gear(base: &Connection, wanted: &Value, done: &mut Vec<String>) -> Result<()> {
    let worn = worn_gear(base)?;
    for (key, value) in wanted.as_object().into_iter().flatten() {
        let (slot, what) = key.split_once(':').unwrap_or((key, ""));
        let Some(piece) = worn.iter().find(|piece| piece.slot == slot) else { bail!("You wear nothing there any more.") };
        let set = |column: &str, value: &dyn rusqlite::ToSql| base.execute(&format!("UPDATE GearItemsDynamic SET {column} = ?1 WHERE GearID = ?2 AND GearVariation = ?3"), params![value, piece.id, piece.variation]);
        let shown = match what {
            "offence" | "defence" | "cooldown" => {
                let (column, now) = match what { "offence" => ("OffenseStat", piece.offence), "defence" => ("DefenseStat", piece.defence), _ => ("CooldownStat", piece.cooldown) };
                let value = clamp(value, 0, if what == "cooldown" { 100 } else { GOD }.max(now), what)?;
                set(column, &value)?;
                value.to_string()
            }
            "trait" => {
                let at = clamp(value, 0, known("traits").len() as i64, "Trait")? as usize;
                let one = at.checked_sub(1).map(|at| &known("traits")[at]);
                set("GeneralAbility1", &one.map(|row| row[0].text()))?;
                one.map_or("none".into(), |row| row[1].string())
            }
            _ => bail!("Unknown value {key}."),
        };
        done.push(format!("{}: {what} {shown}", piece.name));
    }
    Ok(())
}

fn change_floo(base: &Connection, wanted: &Value, done: &mut Vec<String>) -> Result<()> {
    let house = house(base)?;
    for (id, value) in wanted.as_object().into_iter().flatten() {
        let Some(flame) = flames(&house).find(|flame| flame[0] == id.as_str()) else { bail!("Unknown Floo Flame.") };
        if on(value) {
            base.execute("INSERT INTO MapLocationDataDynamic (MapLocationID, State) VALUES (?1, ?2) ON CONFLICT (MapLocationID) DO UPDATE SET State = excluded.State", params![id, OPEN])?;
            unlock(base, id)?;
        } else {
            base.execute("UPDATE MapLocationDataDynamic SET State = 8 WHERE MapLocationID = ?1", [id])?;
            base.execute("DELETE FROM LocksDynamic WHERE LockID = ?1", [id])?;
        }
        done.push(format!("{}: {}", flame[1].text(), if on(value) { "open" } else { "closed" }));
    }
    // The trophy counts the open flames.
    let mut open = 0i64;
    for flame in flames(&house) { open += i64::from(flame_state(base, flame[0].text())? == OPEN); }
    base.execute("UPDATE AchievementDynamic SET Instances = ?1 WHERE AchievementID = 'PFA_34' AND IsComplete = 0", [open])?;
    Ok(())
}

fn find_page(base: &Connection, page: &Value) -> Result<()> {
    base.execute("UPDATE MapLocationDataDynamic SET State = ?1 WHERE MapLocationID = ?2", params![FOUND, page[1].text()])?;
    let row = list(&page[2]);
    let real = |at: usize| row[at].as_f64().unwrap_or(0.0);
    base.execute("INSERT INTO WorldObjectDynamic (WorldObjectID, WorldObjectUID, ParentUID, EInteractiveState, ObjectName, LevelName, XPos, YPos, ZPos, ZRot) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
        ON CONFLICT (WorldObjectUID) DO UPDATE SET EInteractiveState = excluded.EInteractiveState", params![row[0].text(), row[1].as_i64(), row[2].as_i64(), row[3].as_i64(), row[4].text(), row[5].text(), real(6), real(7), real(8), real(9)])?;
    if let Some(name) = page[3].as_str() {
        for part in ["PageSpawned", "PageCollected"] { set_value(base, "Player", &format!("{part}{name}"), "1")?; }
    }
    Ok(())
}

/// "H013_M02" is the recipe "Recipe_Wand14_Var3".
fn handle_recipe(id: &str) -> Option<String> {
    let (handle, colour) = id.strip_prefix('H')?.split_once("_M")?;
    Some(format!("Recipe_Wand{:02}_Var{}", handle.parse::<u32>().ok()? + 1, colour.parse::<u32>().ok()? + 1))
}

fn fill_collection(base: &Connection, name: &str, done: &mut Vec<String>) -> Result<()> {
    let Some((_, label, _)) = COLLECTIONS.iter().find(|(known, ..)| *known == name) else { bail!("Unknown collection.") };
    if name == "pages" {
        for page in known("pages") { if page_left(base, page)? { find_page(base, page)?; } }
        done.push((*label).into());
        return Ok(());
    }
    let left = texts(base, "SELECT DISTINCT c.ItemID FROM CollectionDynamic c WHERE c.CategoryID = ?1 AND NOT EXISTS (SELECT 1 FROM CollectionDynamic o WHERE o.CategoryID = ?1 AND o.ItemID = c.ItemID AND o.ItemState = 'Obtained')", [name])?;
    let time = now(base)?;
    for id in left {
        base.execute("UPDATE CollectionDynamic SET ItemState = 'Obtained', UpdateTime = ?1 WHERE CategoryID = ?2 AND ItemID = ?3", params![time, name, id])?;
        match name {
            "Traits" => {
                let short = id.trim_start_matches("Gear_");
                unlock(base, &format!("GearTrait_{short}"))?;
                learn(base, &format!("Recipe_GearTrait_{short}"))?;
            }
            "Conjurations" => learn(base, &format!("Recipe_Transfiguration_{id}"))?,
            "WandStyle" => {
                unlock(base, &id)?;
                if let Some(recipe) = handle_recipe(&id) { learn(base, &recipe)?; }
            }
            "Gear" => {
                unlock(base, &id)?;
                if !has(base, "SELECT 1 FROM InventoryDynamic WHERE CharacterID = 'Player0' AND HolderID = 'CostumeStorage' AND ItemID = ?1", [&id])? { put(base, "CostumeStorage", &id, 1)?; }
            }
            _ => {}
        }
    }
    if name == "Conjurations" { for id in known("conjuring") { unlock(base, id.text())?; } }
    done.push((*label).into());
    Ok(())
}

fn change_trophies(base: &Connection, wanted: &Value, done: &mut Vec<String>) -> Result<()> {
    let set = |id: &str, count: i64, names: &str| -> Result<()> {
        if base.execute("UPDATE AchievementDynamic SET Instances = ?2, OneOfEach = ?3 WHERE AchievementID = ?1", params![id, count, names])? == 0 {
            base.execute("INSERT INTO AchievementDynamic (AchievementID, Instances, IsComplete, OneOfEach, RewardsDelayed) VALUES (?1, ?2, 0, ?3, 0)", params![id, count, names])?;
        }
        Ok(())
    };
    for (key, value) in wanted.as_object().into_iter().flatten() {
        if let Some((id, name, goal, _)) = COUNTERS.iter().find(|(id, ..)| id == key) {
            let count = clamp(value, 0, (goal - 1).max(counted(base, id)?), name)?;
            set(id, count, "")?;
            done.push(format!("{name}: {count} of {goal}"));
        } else if let Some(trophy) = one_of_each().into_iter().find(|trophy| trophy.key == key) {
            let mut names = done_of(base, trophy.id)?;
            let mut left = still(&trophy.all, &names);
            if !on(value) || left.len() < 2 { continue }
            left.pop();
            let count = counted(base, trophy.id)? + left.len() as i64;
            names.extend(left.into_iter().map(str::to_owned));
            set(trophy.id, count, &(names.join(",") + ","))?;
            done.push(format!("{}: one left", trophy.name));
        } else {
            bail!("Unknown trophy.");
        }
    }
    Ok(())
}

fn change_panels(base: &Connection, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (part, wanted) in each(changes, "panels") {
        match part {
            "gear" => change_gear(base, wanted, done)?,
            "floo" => change_floo(base, wanted, done)?,
            "trophies" => change_trophies(base, wanted, done)?,
            "teleport" => {
                let at = clamp(&wanted["place"], 0, places().count() as i64, "Place")?;
                let Some(place) = at.checked_sub(1).and_then(|at| places().nth(usize::try_from(at).ok()?)) else { continue };
                if !outside(base)? { bail!("This save was made inside a dungeon: leave it first."); }
                for (name, at) in [("LocX", 3), ("LocY", 4), ("LocZ", 5)] { set_value(base, "Player", name, &format!("{:.6}", place[at].as_f64().unwrap_or(0.0)))?; }
                done.push(format!("Teleported: {}", place[1].text()));
            }
            "spells" | "talents" => for (id, value) in wanted.as_object().into_iter().flatten() {
                let Some(row) = known(part).iter().find(|row| row[0] == id.as_str()) else { bail!("Unknown value {id}.") };
                match (part, on(value)) {
                    ("spells", true) => unlock(base, id)?,
                    ("spells", false) => { base.execute("DELETE FROM LocksDynamic WHERE LockID = ?1", [id])?; }
                    (_, true) => { base.execute("INSERT OR IGNORE INTO PerkDynamic (PerkID, Level) VALUES (?1, 1)", [id])?; }
                    (_, false) => { base.execute("DELETE FROM PerkDynamic WHERE PerkID = ?1", [id])?; }
                }
                done.push(format!("{}: {}", row[1].text(), yes(on(value))));
            },
            "collections" => for (name, value) in wanted.as_object().into_iter().flatten() { if on(value) { fill_collection(base, name, done)?; } },
            "character" => for (key, value) in wanted.as_object().into_iter().flatten() {
                if key == "house" {
                    let house = HOUSES[clamp(value, 0, 3, "House")? as usize];
                    set_value(base, "Player", "HouseID", house)?;
                    done.push(format!("House: {house}"));
                } else if on(value) {
                    base.execute("UPDATE MiscDataDynamic SET DataValue = '0.0' WHERE DataOwner = 'Player' AND DataName IN ('AvadaKedavraCooldown', 'ImperiusCooldown')", [])?;
                    done.push("Avada Kedavra and Imperio ready".into());
                }
            },
            _ => bail!("Unknown values {part}."),
        }
    }
    Ok(())
}

fn change_items(base: &Connection, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let items = inventory(base)?;
    let held = |at: &str| items.iter().find(|item| item["ref"] == at).ok_or_else(|| Error::new("This item is no longer in the save."));
    let place = |at: &str| at.split_once(':').map(|(holder, slot)| (holder.to_owned(), slot.parse::<i64>().unwrap_or(-1))).unwrap_or_default();
    for (at, quantity) in each(changes, "quantities") {
        let item = held(at)?;
        if item["editable"] != true { bail!("{} has no quantity.", item["name"].text()); }
        let quantity = clamp(quantity, 1, item["max"].as_i64().unwrap_or(STACK), item["name"].text())?;
        let (holder, slot) = place(at);
        base.execute("UPDATE InventoryDynamic SET Count = ?1 WHERE CharacterID = 'Player0' AND HolderID = ?2 AND SlotNumber = ?3", params![quantity, holder, slot])?;
        done.push(format!("{} x{quantity}", item["name"].text()));
    }
    for at in list(changes.key("remove")) {
        let item = held(at.text())?;
        if item["removable"] != true { return kept_on(item); }
        let (holder, slot) = place(at.text());
        base.execute("UPDATE InventoryDynamic SET ItemID = NULL, Variation = NULL, Count = 0 WHERE CharacterID = 'Player0' AND HolderID = ?1 AND SlotNumber = ?2", params![holder, slot])?;
        done.push(format!("{} removed", item["name"].text()));
    }
    for wanted in list(changes.key("add")) {
        let Some((category, row)) = item_of(wanted.key("id").text()) else { bail!("Unknown item.") };
        let (id, name, holder) = (row[0].text(), row[1].text(), holder_of(category, row[0].text()));
        let slot: Option<(i64, i64)> = base.query_row("SELECT SlotNumber, Count FROM InventoryDynamic WHERE CharacterID = 'Player0' AND HolderID = ?1 AND ItemID = ?2", [holder, id], |row| Ok((row.get(0)?, row.get(1)?))).optional()?;
        if holder == BROOMS {
            if slot.is_some() { bail!("You already have the {name}."); }
            put(base, holder, id, 1)?;
            base.execute("UPDATE CollectionDynamic SET ItemState = 'Obtained', UpdateTime = ?1 WHERE CategoryID = 'Brooms' AND ItemID = ?2", params![now(base)?, id])?;
            for lock in ["BroomAvailable", "Vendor_Broom_Acquired"] { unlock(base, lock)?; }
            done.push(added(name, None, 1));
            continue;
        }
        let quantity = clamp_or(wanted.key("quantity"), 1, 1, STACK, "Quantity")?;
        let quantity = match slot {
            Some((slot, held)) => {
                let quantity = more(held, quantity).min(STACK).max(held);
                base.execute("UPDATE InventoryDynamic SET Count = ?1 WHERE CharacterID = 'Player0' AND HolderID = ?2 AND SlotNumber = ?3", params![quantity, holder, slot])?;
                quantity
            }
            None => { put(base, holder, id, quantity)?; quantity }
        };
        done.push(added(name, Some(quantity), 1));
    }
    Ok(())
}

fn kept_on(item: &Value) -> Result<()> {
    bail!("{} cannot be removed here.", item["name"].text())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let wanted = changes.key("character").text();
    let Some(file) = save_files(path)?.into_iter().find(|file| name_in(path, file) == wanted) else { bail!("{wanted} is not in this save.") };
    let save = open(&file)?;
    let mut done = Vec::new();
    change_panels(&save.base, changes, &mut done)?;
    change_fields(&save.base, changes, &mut done)?;
    change_items(&save.base, changes, &mut done)?;
    let state: String = save.base.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if state != "ok" { bail!("The edited save could not be checked: nothing was written."); }
    write(&file, &save.bytes()?)?;
    Ok(json!({ "written": [name_in(path, &file)], "changes": done }))
}

pub fn catalog() -> Value {
    Value::Object(world()["items"].as_object().into_iter().flatten().map(|(category, rows)| (category.clone(), list(rows).iter().map(|row| offer(row[0].clone(), row[1].text(), 0, false)).collect())).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLES: &str = "
        CREATE TABLE AchievementDynamic (AchievementID TEXT COLLATE NOCASE, Instances INT, IsComplete INT, OneOfEach TEXT COLLATE NOCASE, RewardsDelayed INTEGER);
        CREATE TABLE CollectionDynamic (CategoryID TEXT COLLATE NOCASE NOT NULL, SubcategoryID TEXT COLLATE NOCASE NOT NULL, ItemID TEXT COLLATE NOCASE NOT NULL, ItemState TEXT COLLATE NOCASE NOT NULL, UpdateTime INTEGER NOT NULL);
        CREATE TABLE EquippedGearDynamic (ActorID TEXT COLLATE NOCASE NOT NULL, SlotID TEXT COLLATE NOCASE NOT NULL, GearID TEXT COLLATE NOCASE NOT NULL, GearVariation TEXT COLLATE NOCASE DEFAULT None);
        CREATE TABLE GearItemsDynamic (GearID TEXT COLLATE NOCASE NOT NULL, GearVariation TEXT COLLATE NOCASE NOT NULL DEFAULT None, GearLevel INTEGER NOT NULL DEFAULT 0, OffenseStat INTEGER NOT NULL DEFAULT 0, DefenseStat INTEGER NOT NULL DEFAULT 0, CooldownStat INTEGER DEFAULT 0,
            GeneralAbility1 TEXT COLLATE NOCASE, GeneralAbility2 TEXT COLLATE NOCASE, GeneralAbility3 TEXT COLLATE NOCASE, GearAppearanceOverrideID TEXT COLLATE NOCASE, IsIdentified INTEGER DEFAULT 1, StatUpgrades INTEGER DEFAULT 0, GearTags TEXT COLLATE NOCASE);
        CREATE TABLE InventoryDynamic (CharacterID TEXT COLLATE NOCASE NOT NULL, HolderID TEXT COLLATE NOCASE NOT NULL DEFAULT ActorBackpack, SlotNumber INTEGER NOT NULL, ItemID TEXT COLLATE NOCASE, Variation TEXT COLLATE NOCASE, Count INTEGER NOT NULL DEFAULT 0,
            Stolen BOOLEAN NOT NULL DEFAULT 0, UniqueItem BOOLEAN NOT NULL DEFAULT 0, KeepOnReset BOOLEAN NOT NULL DEFAULT 0, UpdateTime INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (CharacterID, HolderID, SlotNumber));
        CREATE TABLE LocksDynamic (LockID TEXT COLLATE NOCASE PRIMARY KEY, ELockState INTEGER NOT NULL DEFAULT 0);
        CREATE TABLE LootItemsDynamic (ItemID TEXT COLLATE NOCASE NOT NULL, Looted BOOLEAN NOT NULL DEFAULT 0, ItemRandomWeight INTEGER DEFAULT 0, ItemAdjustedWeight INTEGER DEFAULT 0, Variation TEXT COLLATE NOCASE);
        CREATE TABLE MapLocationDataDynamic (MapLocationID TEXT COLLATE NOCASE PRIMARY KEY, State INTEGER);
        CREATE TABLE MiscDataDynamic (DataOwner TEXT COLLATE NOCASE NOT NULL, DataName TEXT COLLATE NOCASE NOT NULL, DataValue TEXT COLLATE NOCASE NOT NULL, PRIMARY KEY (DataOwner, DataName));
        CREATE TABLE PerkDynamic (PerkID TEXT COLLATE NOCASE PRIMARY KEY, Level INTEGER NOT NULL DEFAULT 0);
        CREATE TABLE WorldObjectDynamic (WorldObjectID TEXT COLLATE NOCASE, WorldObjectUID INTEGER PRIMARY KEY, ParentUID INTEGER, EInteractiveState INTEGER, ObjectName TEXT COLLATE NOCASE, LevelName TEXT COLLATE NOCASE, XPos REAL DEFAULT 0, YPos REAL DEFAULT 0, ZPos REAL DEFAULT 0, ZRot REAL DEFAULT 0);
        INSERT INTO MiscDataDynamic VALUES ('ExperienceManager', 'ExperiencePoints', '300'), ('Player0', 'PerkPoints', '0'), ('Player0', 'BaseInventoryCapacity', '20'), ('Player', 'Focus', '10'), ('Player', 'HouseID', 'Ravenclaw'),
            ('Player', 'PlayerFirstName', 'Ada'), ('Player', 'PlayerLastName', 'Quill'), ('Player', 'World', 'Overland'), ('Player', 'LocX', '1.0'), ('Player', 'LocY', '2.0'), ('Player', 'LocZ', '3.0');
        INSERT INTO InventoryDynamic (CharacterID, HolderID, SlotNumber, ItemID, Count) VALUES ('Player0', 'ResourceInventory', 0, 'Knuts', 120), ('Player0', 'HealthPotionStorage', 0, 'WoundCleaning', 3);
        INSERT INTO CollectionDynamic VALUES ('Revelio', 'Hogwarts', 'Page1', 'Unknown', 5);
        INSERT INTO GearItemsDynamic (GearID, OffenseStat, DefenseStat) VALUES ('Hand_001', 5, 7);
        INSERT INTO EquippedGearDynamic (ActorID, SlotID, GearID) VALUES ('Player0', 'HAND', 'Hand_001');";

    struct File(PathBuf);
    impl File {
        /// A save made here: no save of a player is kept with the sources.
        fn new(name: &str) -> Self {
            let base = Connection::open_in_memory().unwrap();
            base.execute_batch(TABLES).unwrap();
            let mut data = b"GVAS before".to_vec();
            data.extend(NAME);
            data.extend(4u64.to_le_bytes());
            data.extend(KIND);
            data.extend(0u32.to_le_bytes());
            let at = data.len();
            data.extend(b"what follows");
            let save = Save { data, image: at..at, base };
            let folder = std::env::temp_dir().join(format!("gte-hogwarts-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("ue4savegame.ps5.sav"), save.bytes().unwrap()).unwrap();
            Self(folder)
        }
        fn change(&self, mut changes: Value) -> Result { changes["character"] = "ue4savegame.ps5.sav".into(); apply(&self.0, &changes) }
        fn save(&self) -> Save { open(&self.0.join("ue4savegame.ps5.sav")).unwrap() }
        fn seen(&self) -> Value { inspect(&self.0).unwrap()["characters"][0].clone() }
    }
    impl Drop for File { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    #[test]
    fn a_student_changes() {
        let file = File::new("change");
        assert_eq!((file.seen()["name"].clone(), file.seen()["place"].clone()), (json!("Ada Quill"), json!("Ravenclaw")));
        file.change(json!({ "fields": { "Level": 40, "Talent points": 48, "Galleons": 5_000_000 }, "panels": { "gear": { "HAND:defence": 9999, "HAND:trait": 1 }, "character": { "house": 3 } } })).unwrap();
        let save = file.save();
        assert_eq!((money(&save.base).unwrap(), house(&save.base).unwrap(), level_of(whole(&save.base, "ExperienceManager", "ExperiencePoints").unwrap().unwrap())), (5_000_000, "Slytherin".into(), 40));
        let gloves = &worn_gear(&save.base).unwrap()[0];
        assert_eq!((gloves.offence, gloves.defence, gloves.trait_.as_deref()), (5, 9999, Some(known("traits")[0][0].text())));
        assert!(save.data.starts_with(b"GVAS before") && save.data.ends_with(b"what follows"));
    }

    #[test]
    fn every_button_can_be_pressed() {
        let file = File::new("presets");
        let presets = crate::js::list(&file.seen()["presets"]).to_vec();
        assert!(["god", "level", "money", "spells", "talents", "floo"].iter().all(|id| presets.iter().any(|preset| preset["id"] == *id)));
        for preset in presets.iter().filter(|preset| preset["icon"] != "trophy") { file.change(preset["changes"].clone()).unwrap_or_else(|error| panic!("{}: {error}", preset["id"])); }
        let left: Vec<String> = crate::js::list(&file.seen()["presets"]).iter().map(|preset| preset["id"].string()).collect();
        assert!(!left.iter().any(|id| ["level", "money", "spells", "talents", "floo"].contains(&id.as_str())), "{left:?}");
    }

    #[test]
    fn a_teleport_needs_the_open_world() {
        let file = File::new("teleport");
        file.change(json!({ "panels": { "teleport": { "place": 3 } } })).unwrap();
        assert_ne!(value_of(&file.save().base, "Player", "LocX").unwrap().unwrap(), "1.0");
        let mut save = file.save();
        set_value(&save.base, "Player", "World", "Dungeon").unwrap();
        save.data = save.bytes().unwrap();
        std::fs::write(file.0.join("ue4savegame.ps5.sav"), &save.data).unwrap();
        assert!(file.change(json!({ "panels": { "teleport": { "place": 3 } } })).is_err());
    }

    #[test]
    fn an_unknown_or_cut_save_is_refused() {
        let file = File::new("cut");
        let path = file.0.join("ue4savegame.ps5.sav");
        let whole = std::fs::read(&path).unwrap();
        std::fs::write(&path, &whole[..whole.len() / 2]).unwrap();
        assert!(inspect(&file.0).is_err());
        assert!(file.change(json!({ "fields": { "Level": 2 } })).is_err());
        assert_eq!(std::fs::read(&path).unwrap().len(), whole.len() / 2);
    }
}
