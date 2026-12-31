//! Ghost of Tsushima (dis.dat, memory.dat) and Ghost of Yōtei (memory.dat).
//!
//! A header, then lists: how many, and for each one its name and its values. The
//! checksum and the header of Tsushima come from ghostoftsushima-save-converter (KOVRlN,
//! MIT), its list of resources from universal-save-editor (Lucasifium, GPL-3.0). The
//! rest, and Yōtei, was read in saves of testers.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

fn odd() -> Error { Error::new("This save has a value this editor does not know: nothing can be changed safely.") }

/// What a version of the game writes, and where.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Kind {
    magic: u32, size: usize, sum: Option<usize>,
    /// Is the version of the file added to the checksum, outside the bytes it counts?
    version: Option<usize>,
    /// An item: its length, then where its mark, its number and the copy of the number are.
    item: usize, mark: usize, many: usize, copy: usize,
    yotei: bool,
}

/// The first versions on PS4 have no checksum.
const FIRST: Kind = Kind { magic: 0x142, size: 4, sum: None, version: None, item: 12, mark: 0, many: 4, copy: 8, yotei: false };
const TSUSHIMA: Kind = Kind { magic: 0x14E, size: 4, sum: Some(8), version: Some(12), item: 20, mark: 0, many: 4, copy: 8, yotei: false };
const YOTEI: Kind = Kind { magic: 0x150, size: 8, sum: Some(12), version: None, item: 21, mark: 4, many: 5, copy: 9, yotei: true };
const HEADER: usize = 16;

/// Resources: (name in the save, name in the game).
const T_RESOURCES: [(&str, &str); 13] = [("Supplies", "Supplies"), ("Flowers", "Flowers"), ("NGPFlowers", "Ghost Flowers"), ("IngredCoreBamboo", "Bamboo"), ("IngredUpgradeYew", "Yew Wood"), ("IngredUpgradeWaxTree", "Wax Wood"),
    ("IngredCoreOre", "Iron"), ("IngredUpgradeSteel", "Steel"), ("IngredUpgradeGold", "Gold"), ("IngredCoreLinen", "Linen"), ("IngredUpgradeLeather", "Leather"), ("IngredUpgradeSilk", "Silk"), ("Hide", "Predator Hides")];
const T_AMMO: [(&str, &str); 16] = [("ArrowNormal", "Arrows"), ("ArrowPiercing", "Piercing Arrows"), ("ArrowFire", "Fire Arrows"), ("ArrowExplosive", "Explosive Arrows"), ("ArrowHeavy", "Heavy Arrows"), ("DartInstantPoison", "Poison Darts"), ("DartHallucination", "Hallucination Darts"),
    ("AmmoThrowingDagger", "Kunai"), ("AmmoSmokeBomb", "Smoke Bombs"), ("AmmoStickyBomb", "Sticky Bombs"), ("AmmoFireBomb", "Black Powder Bombs"), ("AmmoNoisemaker", "Firecrackers"), ("AmmoBell", "Wind Chimes"), ("AmmoFireBlade", "Fire Sword"), ("AmmoFlashBomb", "Flash Bombs"), ("AmmoConcussionBomb", "Concussion Bombs")];
const Y_RESOURCES: [(&str, &str); 18] = [("Mon", "Mon (money)"), ("Flowers", "Flowers"), ("NGPFlowers", "Ghost Flowers"), ("IngredComMetal", "Metal"), ("IngredRarMetal", "Rare metal"), ("IngredUncPowder", "Gunpowder"), ("IngredComFood", "Food"), ("IngredUncfood", "Uncommon food"),
    ("IngredComCloth", "Cloth"), ("IngredComWood", "Wood"), ("IngredRarWood", "Rare wood"), ("IngredComPlant", "Plants"), ("AinuArtifact", "Ainu artifacts"), ("CVCurrency", "Special money CV"), ("NVCurrency", "Special money NV"), ("GVCurrency", "Special money GV"), ("SVCurrency", "Special money SV"), ("LegendsHealing", "Legends: healing")];
const Y_AMMO: [(&str, &str); 21] = [("ArrowNormal", "Arrows"), ("ArrowFire", "Fire arrows"), ("ArrowPoison", "Poison arrows"), ("ArrowHeavy", "Heavy arrows"), ("ArrowDisarm", "Disarming arrows"), ("ArrowPiercing", "Piercing arrows"), ("ArrowExplosive", "Explosive arrows"),
    ("BulletNormal", "Matchlock bullets"), ("BulletShrapnel", "Shrapnel bullets"), ("AmmoBulletPistol", "Pistol bullets"), ("AmmoThrowingDagger", "Kunai"), ("AmmoFireBomb", "Fire bombs"), ("AmmoConcussionBomb", "Concussion bombs"), ("AmmoSmokeBomb", "Smoke bombs"), ("AmmoFlashBomb", "Flash bombs"),
    ("AmmoStickyBomb", "Sticky bombs"), ("AmmoCaltrops", "Caltrops"), ("AmmoSake", "Sake"), ("AmmoFireWeapon", "Oil to light the weapons"), ("AmmoMetsubushi", "Metsubushi"), ("AmmoShroudBomb", "Shroud bombs")];
/// (name in the save, label, which of the three numbers: to spend or in all, highest)
const T_POINTS: [(&str, &str, usize, i64); 3] = [("Talent", "Technique points to spend", 0, 999), ("HealthPiece", "Health raised (hot springs)", 2, 99), ("SamuraiPoint", "Resolve raised (bamboo)", 2, 99)];
const Y_POINTS: [(&str, &str, usize, i64); 4] = [("TalentSkillStatue", "Skill points to spend (altars)", 0, 999), ("WolfBond", "Wolf bond points to spend", 0, 999), ("HealthPiece", "Health raised (hot springs)", 2, 99), ("SamuraiPoint", "Spirit raised (bamboo)", 2, 99)];
/// Equipment of Tsushima that grows: (name in the save, name in the game, highest level).
const T_GEAR: [(&str, &str, i64); 13] = [("SwordKatana", "Sakai Katana", 7), ("AssassinTanto", "Sakai Tanto", 3), ("Mediumbow", "Half Bow", 3), ("Longbow", "Longbow", 3), ("ChestSakai", "Sakai Clan Armor", 3), ("ChestSamurai", "Samurai Clan Armor", 3), ("ChestTraveler", "Traveler's Attire", 3),
    ("ChestRonin", "Ronin Attire", 3), ("ChestKensei", "Kensei Armor", 3), ("ChestGosaku", "Gosaku's Armor", 3), ("ChestArcher", "Tadayori's Armor", 3), ("ChestNinja", "Ghost Armor", 3), ("ChestMonkey", "Sarugami Armor", 3)];
/// The same for Yōtei, by the place it is worn at.
const Y_GEAR: [(&str, &str, i64); 6] = [("WeaponSword", "Katana", 5), ("WeaponSword2", "Dual katanas", 5), ("WeaponSecondaryMelee1", "Second weapon 1", 5), ("WeaponSecondaryMelee2", "Second weapon 2", 5), ("WeaponSecondaryMelee3", "Second weapon 3", 5), ("ArmorChest", "Armor worn", 5)];
/// The charms of Yōtei have numbers that end the same way.
const CHARM: [u8; 6] = [0xA3, 0x11, 0x88, 0x3B, 0x0A, 0xA0];
const T_RICH: i64 = 99_999_999;
const Y_RICH: i64 = 999_999_999;
const PLENTY: i64 = 999;
/// Clothes of Legends: (start of the names, panel, title).
const WARDROBE: [(&[&str], &str, &str); 5] = [
    (&["HalfMask", "Half", "Mask", "Full", "TrailerMask"], "masks", "Legends: masks"), (&["Helm", "Banner", "Straw", "Mongol", "Headband", "Hats", "Band"], "hats", "Legends: helmets and hats"),
    (&["Emote", "SwordSwingFx"], "emotes", "Legends: emotes and sword effects"), (&["Saya", "DualSaya", "Kusa", "Spear", "Odachi"], "sayas", "Legends: sword kits and weapons"), (&[""], "outfits", "Legends: outfits"),
];

struct Spot { name: String, at: usize }

struct Save { data: Vec<u8>, kind: Kind }

/// A name of a list: letters and digits, after their number.
fn name_at(data: &[u8], at: usize) -> Option<(&str, usize)> {
    let length = data.u32(at).ok()? as usize;
    let text = data.get(at + 4..at + 4 + length)?;
    ((1..=48).contains(&length) && text.iter().all(|letter| letter.is_ascii_alphanumeric() || *letter == b'_')).then_some((std::str::from_utf8(text).ok()?, at + 4 + length))
}

/// A name as the game writes it.
fn written(name: &str) -> Vec<u8> { [&(name.len() as u32).to_le_bytes()[..], name.as_bytes()].concat() }

/// The list whose first name is `first`: each name, and where its `size` bytes of values are.
fn list_from(data: &[u8], first: &str, size: usize, has: &str) -> Vec<Spot> {
    let mut from = HEADER;
    while let Some(start) = find(data, &written(first), from) {
        from = start + 1;
        let Some(count) = start.checked_sub(4).and_then(|at| data.u32(at).ok()).filter(|count| (2..5000).contains(count)) else { continue };
        let (mut all, mut at) = (Vec::new(), start);
        while all.len() < count as usize {
            let Some((name, end)) = name_at(data, at).filter(|one| one.1 + size <= data.len()) else { break };
            all.push(Spot { name: name.into(), at: end });
            at = end + size;
        }
        if all.len() == count as usize && all.iter().any(|one| one.name == has) { return all }
    }
    Vec::new()
}

/// Something of Yōtei: its number, is it owned, the place it is worn at, where its level is.
struct Piece { id: [u8; 8], state: usize, owned: bool, place: String, level: usize }

impl Save {
    fn read(data: Vec<u8>, yotei: bool) -> Result<Self> {
        let kind = [FIRST, TSUSHIMA, YOTEI].into_iter().find(|kind| data.as_slice().u32(0).is_ok_and(|magic| magic == kind.magic));
        let Some(kind) = kind.filter(|kind| kind.yotei == yotei) else { bail!("This is not a decrypted save of {}.", if yotei { "Ghost of Yōtei" } else { "Ghost of Tsushima" }) };
        let save = Self { data, kind };
        if save.size()? > save.data.len() || save.size()? < 0x400 { return Err(odd()) }
        if let Some(at) = kind.sum { if save.data.as_slice().u32(at)? != save.checksum()? { bail!("The checksum of this save is wrong: it is damaged, or not decrypted.") } }
        Ok(save)
    }

    fn size(&self) -> Result<usize> { Ok(self.data.as_slice().u32(self.kind.size)? as usize) }

    /// The bytes after the header, their number, the kind of the file and its version.
    fn checksum(&self) -> Result<u32> {
        let size = self.size()?;
        let version = self.kind.version.map_or(Ok(0), |at| self.data.as_slice().u32(at))?;
        Ok(self.data.get(HEADER..size).ok_or_else(odd)?.iter().fold(0u32, |sum, byte| sum.wrapping_add((*byte).into())).wrapping_add(size as u32).wrapping_add(self.kind.magic).wrapping_add(version))
    }

    fn close(mut self) -> Result<Vec<u8>> {
        if let Some(at) = self.kind.sum { let sum = self.checksum()?; self.put(at, sum) }
        Ok(self.data)
    }

    fn content(&self) -> &[u8] { &self.data[..self.size().unwrap_or(self.data.len()).min(self.data.len())] }

    fn int(&self, at: usize) -> i64 { self.data.as_slice().u32(at).unwrap_or(0).into() }

    fn put(&mut self, at: usize, value: u32) { self.data[at..at + 4].copy_from_slice(&value.to_le_bytes()); }

    fn items(&self) -> Vec<Spot> { list_from(self.content(), "ArrowNormal", self.kind.item, "Flowers") }

    /// Points: to spend, spent, in all.
    fn points(&self) -> Vec<Spot> { list_from(self.content(), "Xp", 12, "StanceUnlock") }

    fn wardrobe(&self) -> Vec<Spot> {
        if self.kind.yotei { list_from(self.content(), "HalfShog101", 2, "SayaBase01") } else { list_from(self.content(), "HalfMaskKamakura", 2, "Saya00") }
    }

    /// Where the level of each piece of Tsushima is.
    fn gear(&self) -> Vec<Spot> {
        let data = self.content();
        let last = if self.kind == FIRST { 1 } else { 2 };
        let mut from = HEADER;
        while let Some(start) = find(data, &written("HeadHelmet01"), from) {
            from = start + 1;
            let Some(count) = start.checked_sub(4).and_then(|at| data.u32(at).ok()).filter(|count| (50..2000).contains(count)) else { continue };
            let (mut all, mut at) = (Vec::new(), start);
            while all.len() < count as usize {
                // Its name, its dye, its level, its ammunition, a mark or two.
                let Some((name, end)) = name_at(data, at) else { break };
                let Some((_, next)) = name_at(data, end + 12) else { break };
                all.push(Spot { name: name.into(), at: end + 8 });
                at = next + last;
            }
            if all.len() == count as usize { return all }
        }
        Vec::new()
    }

    /// The equipment of Yōtei: a list of numbers, whose first one is not always the same.
    fn pieces(&self) -> Vec<Piece> {
        let data = self.content();
        let mut from = HEADER;
        while let Some(found) = find(data, &written("Present"), from) {
            from = found + 1;
            let Some(count) = found.checked_sub(12).and_then(|at| data.u32(at).ok()).filter(|count| (50..2000).contains(count)) else { continue };
            let (mut all, mut at) = (Vec::new(), found - 8);
            while all.len() < count as usize {
                let one = (|| {
                    let id: [u8; 8] = data.get(at..at + 8)?.try_into().ok()?;
                    let (state, end) = name_at(data, at + 8)?;
                    let (place, end) = name_at(data, end)?;
                    let (_, next) = name_at(data, end + 20)?;
                    (data.get(end..end + 8)? == id && data.len() >= next + 2).then(|| (Piece { id, state: at + 8, owned: state != "Nil", place: place.into(), level: end + 16 }, next + 2))
                })();
                let Some((piece, next)) = one else { break };
                all.push(piece);
                at = next;
            }
            if all.len() == count as usize { return all }
        }
        Vec::new()
    }

    /// Puts other bytes in the content; the file keeps its length.
    fn replace(&mut self, at: usize, old: usize, new: &[u8]) -> Result<()> {
        let size = self.size()?;
        let (total, more) = (self.data.len(), new.len() - old);
        if size + more > total { bail!("There is no room left in this save.") }
        self.data.splice(at..at + old, new.iter().copied());
        self.data.truncate(total);
        self.put(self.kind.size, (size + more) as u32);
        Ok(())
    }
}

fn tables(kind: Kind) -> [(&'static str, &'static [(&'static str, &'static str)], i64); 2] {
    if kind.yotei { [("Resources", &Y_RESOURCES, Y_RICH), ("Ammunition", &Y_AMMO, Y_RICH)] } else { [("Resources", &T_RESOURCES, T_RICH), ("Ammunition", &T_AMMO, T_RICH)] }
}

fn points_of(kind: Kind) -> &'static [(&'static str, &'static str, usize, i64)] { if kind.yotei { &Y_POINTS } else { &T_POINTS } }

/// The panel a piece of clothing goes in.
fn drawer(name: &str) -> &'static str { WARDROBE.iter().find(|one| one.0.iter().any(|start| name.starts_with(start))).map_or("outfits", |one| one.1) }

/// "HalfMaskSakai01" is "Half Mask Sakai 01".
fn spaced(name: &str) -> String {
    let mut out = String::new();
    for letter in name.chars() {
        let last = out.chars().last().unwrap_or(' ');
        if letter.is_ascii_uppercase() && last.is_ascii_lowercase() || letter.is_ascii_digit() && !last.is_ascii_digit() { out.push(' ') }
        out.push(letter);
    }
    out
}

/// (key, label, level, highest)
fn levels(save: &Save) -> Vec<(String, &'static str, usize, i64)> {
    if save.kind.yotei {
        let pieces = save.pieces();
        return Y_GEAR.iter().filter_map(|(place, label, most)| pieces.iter().find(|one| one.owned && one.place == *place && (1..=*most).contains(&save.int(one.level))).map(|one| (place.to_string(), *label, one.level, *most))).collect();
    }
    let gear = save.gear();
    T_GEAR.iter().filter_map(|(name, label, most)| gear.iter().find(|one| one.name == *name).map(|one| (name.to_string(), *label, one.at, *most))).collect()
}

fn sheet(save: &Save, file: &str, folder: &str) -> Sheet {
    let kind = save.kind;
    let mut sheet = Sheet { id: file.into(), file: file.into(), name: if kind.yotei { "Atsu".into() } else { "Jin Sakai".into() }, place: slot_of(folder), panels_name: "Equipment and Legends", ..Sheet::default() };
    let points = save.points();
    for (key, label, which, most) in points_of(kind) {
        let Some(one) = points.iter().find(|one| one.name == *key) else { continue };
        let value = save.int(one.at + which * 4);
        sheet.fields.push(labeled(field(key, value, if *which == 0 { "Points" } else { "Bars" }, 0, (*most).max(value)), label));
    }
    let items = save.items();
    let mut full = [Map::new(), Map::new()];
    for (at, (category, table, most)) in tables(kind).into_iter().enumerate() {
        let wanted = if at == 0 { most } else { PLENTY };
        for (key, label) in table {
            let Some(one) = items.iter().find(|one| one.name == *key) else { continue };
            let many = save.int(one.at + kind.many);
            if many < wanted { full[at].insert(key.to_string(), wanted.into()); }
            let mut line = stack(key, *key, label, category, many, most);
            line["removable"] = false.into();
            sheet.items.push(line);
        }
    }
    let gear: Vec<Value> = levels(save).into_iter().map(|(key, label, at, most)| { let first = i64::from(kind.yotei); entry(key, label, save.int(at) + 1 - first, 1, most + 1 - first) }).collect();
    let grown: Map<String, Value> = gear.iter().filter(|one| one["value"].as_i64() < one["max"].as_i64()).map(|one| (one["key"].string(), one["max"].clone())).collect();
    if !gear.is_empty() { sheet.panels.push(panel("gear", "Levels of the equipment", gear, if kind.yotei { "Only what you wear and hold is listed." } else { "The levels count for the armors you find later too." })) }
    let charms: Vec<Piece> = save.pieces().into_iter().filter(|one| one.id[2..] == CHARM).collect();
    if !charms.is_empty() {
        let owned = charms.iter().filter(|one| one.owned).count();
        sheet.panels.push(panel("charms", "Charms", vec![noted(toggle("all", "Every charm (to try)", owned == charms.len()), &format!("{owned} / {}", charms.len()))], ""));
    }
    let clothes = save.wardrobe();
    for (_, id, title) in WARDROBE {
        let lines: Vec<Value> = clothes.iter().filter(|one| drawer(&one.name) == id).map(|one| toggle(&one.name, &spaced(&one.name), save.data[one.at] != 0)).collect();
        if !lines.is_empty() { sheet.panels.push(panel(id, title, lines, "Legends is played online: do not use there what others can see you did not earn.")) }
    }

    let [rich, armed] = full;
    let money = if kind.yotei { "Mon" } else { "Supplies" };
    let purse: Map<String, Value> = rich.iter().filter(|one| one.0 == money).map(|(key, value)| (key.clone(), value.clone())).collect();
    sheet.button("money", if kind.yotei { "Infinite mon" } else { "Infinite supplies" }, "coin", if kind.yotei { "999,999,999 mon." } else { "99,999,999 supplies." }, json!({ "quantities": purse }));
    sheet.button("resources", "Every resource to the highest", "ore", "Money, flowers, metal, wood, cloth and leather: enough for every upgrade.", json!({ "quantities": rich }));
    sheet.button("ammo", "999 arrows, bombs and tools", "arrow", "The game may show its own limit: they still come back after each shot. The tools you do not have yet are given too.", json!({ "quantities": armed }));
    sheet.button("gear", "Equipment at the highest level", "sword", if kind.yotei { "The weapons in your hands and the armor you wear." } else { "Katana, tanto, bows and armors." }, if grown.is_empty() { json!({}) } else { json!({ "panels": { "gear": grown } }) });
    let bars: Vec<(&str, i64)> = points_of(kind).iter().filter(|one| one.2 == 2).map(|one| (one.0, 99)).collect();
    let spend: Vec<(&str, i64)> = points_of(kind).iter().filter(|one| one.2 == 0).map(|one| (one.0, 99)).collect();
    let (bars, spend) = (sheet.below(&bars), sheet.below(&spend));
    sheet.button("points", if kind.yotei { "99 skill and wolf points" } else { "99 technique points" }, "spell", "Enough to learn everything.", json!({ "fields": spend }));
    sheet.button("god", "God mode: longer bars (to try)", "shield", "Counts 99 hot springs and 99 bamboo stands: more health, and more resolve to heal with.", json!({ "fields": bars }));
    let charms = sheet.unticked(&["charms"]);
    sheet.button("charms", "Every charm (to try)", "amulet", "All the charms of the game.", json!({ "panels": charms }));
    let worn = sheet.unticked(&["masks", "hats", "emotes", "sayas", "outfits"]);
    sheet.button("legends", "Legends: every outfit", "body", "The masks, the helmets, the outfits, the sword kits and the emotes, those of other games too.", json!({ "panels": worn }));
    if kind == FIRST { sheet.warnings.push("This save is from one of the first versions of the game.".into()) }
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes.".into());
    sheet
}

/// "dec_sdimg_suckerpunchUser0_PPSA02225" is "Slot 1".
fn slot_of(folder: &str) -> String {
    let after = |start: &str| folder.split_once(start).and_then(|(_, rest)| rest.split(|letter: char| !letter.is_ascii_digit()).next()?.parse::<u32>().ok());
    if let Some(slot) = after("User") { return format!("Slot {}", slot + 1) }
    if let Some(slot) = after("Auto") { return format!("Automatic save {}", slot + 1) }
    if folder.contains("sdmemory") { "Automatic save".into() } else { String::new() }
}

pub fn is_save(name: &str) -> bool { ["dis.dat", "memory.dat"].contains(&name.to_lowercase().as_str()) }

fn open(path: &Path, yotei: bool) -> Result<(PathBuf, Save)> {
    let file = file_of(path, &is_save, "No dis.dat or memory.dat here: choose the decrypted save folder of the game.")?;
    let save = Save::read(files::read(&file)?, yotei)?;
    if save.items().is_empty() { return Err(odd()) }
    Ok((file, save))
}

fn inspect(path: &Path, yotei: bool) -> Result {
    let (file, save) = open(path, yotei)?;
    let folder = file.parent().map(files::name_of).unwrap_or_default();
    Ok(json!({ "editor": if yotei { "ghost-of-yotei" } else { "ghost-of-tsushima" }, "characters": [sheet(&save, &files::name_of(&file), &folder).json()] }))
}

fn apply(path: &Path, changes: &Value, yotei: bool) -> Result {
    let (file, mut save) = open(path, yotei)?;
    let (kind, mut done) = (save.kind, Vec::new());
    let points = save.points();
    for (key, value) in each(changes, "fields") {
        let Some((_, label, which, most)) = points_of(kind).iter().find(|one| one.0 == key) else { bail!("Unknown value {key}.") };
        let Some(one) = points.iter().find(|one| one.name == key) else { return gone() };
        let at = one.at + which * 4;
        let value = clamp(value, 0, (*most).max(save.int(at)), label)?;
        save.put(at, value as u32);
        done.push(format!("{label} = {value}"));
    }
    let (items, mut lines) = (save.items(), Vec::new());
    for (key, value) in each(changes, "quantities") {
        let Some((label, most)) = tables(kind).iter().find_map(|(_, table, most)| table.iter().find(|one| one.0 == key).map(|one| (one.1, *most))) else { bail!("Unknown item {key}.") };
        let Some(one) = items.iter().find(|one| one.name == key) else { return gone() };
        let value = clamp(value, 0, most.max(save.int(one.at + kind.many)), label)?;
        save.put(one.at + kind.many, value as u32);
        if tables(kind)[1].1.iter().any(|one| one.0 == key) { save.put(one.at + kind.copy, value as u32) }
        // Without this mark, the game believes the player never found any.
        if value > 0 && save.data[one.at + kind.mark] == 0 { save.data[one.at + kind.mark] = 1 }
        lines.push(format!("{label} = {value}"));
    }
    counted(&mut done, "Resources and tools", lines);
    let panels = changes.key("panels");
    let known = levels(&save);
    for (key, value) in each(panels, "gear") {
        let Some((_, label, at, most)) = known.iter().find(|one| one.0 == key) else { bail!("Unknown equipment {key}.") };
        let first = i64::from(kind.yotei);
        let level = clamp(value, 1, most + 1 - first, label)?;
        save.put(*at, (level - 1 + first) as u32);
        done.push(format!("{label}: level {level}"));
    }
    let (clothes, mut lines) = (save.wardrobe(), Vec::new());
    for (_, id, _) in WARDROBE {
        for (key, value) in each(panels, id) {
            let Some(one) = clothes.iter().find(|one| one.name == key && drawer(&one.name) == id) else { bail!("Unknown clothes {key}.") };
            save.data[one.at] = on(value).into();
            lines.push(format!("{}: {}", spaced(key), yes(on(value))));
        }
    }
    counted(&mut done, "Legends", lines);
    if each(panels, "charms").any(|(_, value)| on(value)) {
        // From the last one: each change moves what follows.
        let all: Vec<usize> = save.pieces().into_iter().filter(|one| one.id[2..] == CHARM && !one.owned).map(|one| one.state).collect();
        for at in all.iter().rev() { save.replace(*at, written("Nil").len(), &written("Present"))? }
        done.push(format!("Charms: {} new", all.len()));
    }
    let data = save.close()?;
    let written = keep(&file, &data, |data| Save::read(data.to_vec(), yotei).and_then(|save| if save.items().is_empty() { Err(odd()) } else { Ok(()) }))?;
    Ok(json!({ "written": written, "changes": done }))
}

pub fn catalog() -> Value { json!({}) }

pub mod tsushima {
    use super::*;
    pub fn inspect(path: &Path) -> Result { super::inspect(path, false) }
    pub fn apply(path: &Path, changes: &Value) -> Result { super::apply(path, changes, false) }
}

pub mod yotei {
    use super::*;
    pub fn inspect(path: &Path) -> Result { super::inspect(path, true) }
    pub fn apply(path: &Path, changes: &Value) -> Result { super::apply(path, changes, true) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list: how many, then each name and its values.
    fn list(all: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut out = (all.len() as u32).to_le_bytes().to_vec();
        for (name, values) in all { out.extend(written(name)); out.extend(values) }
        out
    }

    fn numbers(all: &[u32]) -> Vec<u8> { all.iter().flat_map(|one| one.to_le_bytes()).collect() }

    fn made(kind: Kind) -> Vec<u8> {
        let mut body = vec![7u8; 0x400];
        body.extend(list(&[("Xp", numbers(&[1, 0, 9])), ("Talent", numbers(&[2, 3, 1])), ("TalentSkillStatue", numbers(&[2, 3, 0])), ("StanceUnlock", numbers(&[0; 3])), ("HealthPiece", numbers(&[0, 0, 4]))]));
        if kind.yotei {
            body.extend(60u32.to_le_bytes());
            for one in 0..60u8 {
                let id = [&[one, 1][..], &CHARM].concat();
                let (state, place) = if one == 0 { ("Present", "WeaponSword") } else { ("Nil", "Nil") };
                body.extend([&id[..], &written(state), &written(place), &id, &[0xFF; 8], &1u32.to_le_bytes(), &written("Nil"), &[0, 0]].concat());
            }
            body.extend(list(&[("HalfShog101", vec![0, 1]), ("SayaBase01", vec![1, 0])]));
        } else {
            let mut gear: Vec<(String, Vec<u8>)> = (1..=60).map(|one| (format!("HeadHelmet{one:02}"), Vec::new())).collect();
            gear[59].0 = "SwordKatana".into();
            let marks = if kind == FIRST { 1 } else { 2 };
            body.extend(60u32.to_le_bytes());
            for (name, _) in &gear { body.extend([&written(name)[..], &[0xFF; 8], &2u32.to_le_bytes(), &written("Nil"), &vec![0; marks]].concat()) }
            body.extend(list(&[("HalfMaskKamakura", vec![0, 1]), ("Saya00", vec![1, 0])]));
        }
        body.extend(list(&[("ArrowNormal", vec![0; kind.item]), ("Supplies", vec![0; kind.item]), ("Mon", vec![0; kind.item]), ("Flowers", vec![0; kind.item])]));
        let mut data = vec![0u8; HEADER];
        data.extend(body);
        let size = data.len() as u32;
        data.resize(0x3000, 0);
        let mut save = Save { data, kind };
        save.put(0, kind.magic);
        save.put(kind.size, size);
        save.close().unwrap()
    }

    #[test]
    fn the_three_versions_are_read_and_changed() {
        for kind in [FIRST, TSUSHIMA, YOTEI] {
            let folder = tests_folder(&format!("sucker-{:x}", kind.magic)).join("dec_suckerpunchUser2_X");
            std::fs::create_dir_all(&folder).unwrap();
            let file = folder.join("dis.dat");
            std::fs::write(&file, made(kind)).unwrap();
            let read = inspect(&folder, kind.yotei).unwrap()["characters"][0].clone();
            assert_eq!(read["place"], "Slot 3");
            for preset in crate::js::list(&read["presets"]) { apply(&folder, &preset["changes"], kind.yotei).unwrap(); }
            let read = inspect(&folder, kind.yotei).unwrap()["characters"][0].clone();
            assert!(crate::js::list(&read["presets"]).is_empty(), "{}", read["presets"]);
            let save = Save::read(std::fs::read(&file).unwrap(), kind.yotei).unwrap();
            assert_eq!(save.data.len(), 0x3000, "the file keeps its length");
            let arrows = &save.items()[0];
            assert_eq!((save.data[arrows.at + kind.mark], save.int(arrows.at + kind.many), save.int(arrows.at + kind.copy)), (1, PLENTY, PLENTY));
            assert!(save.wardrobe().iter().all(|one| save.data[one.at] == 1));
            if kind.yotei { assert!(save.pieces().iter().all(|one| one.owned)) } else { assert_eq!(levels(&save).iter().map(|one| save.int(one.2)).collect::<Vec<_>>(), [7]) }
            assert!(apply(&folder, &json!({ "quantities": { "Nothing": 1 } }), kind.yotei).is_err());
            assert!(inspect(&folder, !kind.yotei).is_err(), "each game has its editor");
            let mut wrong = std::fs::read(&file).unwrap();
            wrong[0x200] ^= 1;
            std::fs::write(&file, wrong).unwrap();
            assert_eq!(inspect(&folder, kind.yotei).is_err(), kind.sum.is_some(), "the checksum");
        }
    }
}
