//! Lies of P (PS4 and PS5 saves, ue4savegame.ps4.sav and ue4savegame.dpx.sav).
//!
//! GarlicTransfer Enhanced's own editor, written from the saves themselves. No
//! code of another Lies of P editor was used: the only public one has no
//! license.
//!
//! A character save is a plain Unreal Engine 4 save (see gvas.rs). The game
//! names everything with code names ("Consume_Throw_Granade_Fire"); items.json
//! lists the ones found in real saves, and the items of the open save are added
//! to them. The names shown are made from these code names.
use super::common::*;
use super::gvas::{Data, Props, Save};
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const STATS: [(&str, &str); 6] = [("E_VITALITY", "Vitality"), ("E_VIGOR", "Vigor"), ("E_CAPACITY", "Capacity"), ("E_MOTIVITY", "Motivity"),
    ("E_TECHNIQUE", "Technique"), ("E_ADVANCE", "Advance")];
const LEVEL_BASE: i64 = 10; // level = points spent + 10
/// Key, label, property, highest value, note.
const NUMBERS: [(&str, &str, &str, i64, &str); 8] = [
    ("Ergo", "Ergo", "AcquisitionSoul", 999_999_999, ""),
    ("NG+", "New Game+", "NewGamePlus_Round", 1_000_000, "0 for the first game."),
    ("Humanity", "Humanity", "AcquisitionHumanity", 999_999_999, ""),
    ("GoldCoinTree", "Gold Coin Fruits on the tree", "GoldenTreeHarvestableCount", 999_999_999, ""),
    ("HP", "HP", "SecondStat_HeadthPoint", 999_999_999, "The current value: the game brings it back to the character's maximum."),
    ("Fable", "Fable", "SecondStat_FrenzyPoint", 999_999_999, "The current value, 4000 for one slot."),
    ("Legion", "Legion", "SecondStat_SlaveMagazinePoint", 999_999_999, "The current value."),
    ("Deaths", "Deaths", "YouDieCount", 999_999_999, ""),
];
const HANDLE: &str = "WP_PC_HND_";
const BLADE: &str = "WP_PC_BLD_";
/// Boss weapons stop at +5, the others at +10.
const BOSS_WEAPONS: [&str; 8] = ["ChainScythe", "Hwando", "KkabiClub", "NoseStaff", "SevenSword", "TransformGreatSword", "Trident", "UmbrellaSword"];
const SINGLE: [&str; 9] = ["Amulets", "Costumes", "Defense parts", "Gestures", "Key items and collectibles", "Legion arms", "Weapon blades", "Weapon handles", "Weapons"];
const NOT_WORN: &str = "E_NONE";

/// Names the game shows, for the code names that say something else.
const NAMES: [(&str, &str); 10] = [("Consume_Rechargeable_1", "Pulse Cell"), ("Consume_Buff_Frenzy", "Fable Catalyst"), ("Consume_Buff_SlaveMagazine", "Legion Magazine"),
    ("Consume_Buff_sharpness_recovery", "Grinder"), ("Consume_ReturnClockE", "Moonphase Pocket Watch"), ("Consume_Monard_Lamp", "Monad's Lamp"),
    ("Exchange_GoldenFruit", "Gold Coin Fruit"), ("SlaveArm_Normal", "Left Arm of Steel"), ("SlaveArm_AcidLuncher", "Pandemonium"), ("SlaveArm_SniperCannon", "Falcon Eyes")];
/// The parts by the slot they go in.
const WORDS: [(&str, &str); 21] = [("part_bone_", "Frame "), ("part_underskin_", "Converter "), ("part_skin_", "Liner "), ("part_assembly_", "Cartridge "),
    ("AC_", "Amulet "), ("Reinforce_Blade_Common_", "Blade upgrade stone "), ("Reinforce_Hero_", "Boss weapon upgrade stone "),
    ("Reinforce_SlaveArm_", "Legion arm upgrade part "), ("Handle_InfusionStone_", "Crank "), ("HatCostume_", "Hat "), ("Head_Glassess_", "Glasses "),
    ("goldTree_Booster", "Gold Coin tree booster "), ("Consume_ProtectDropErgo_", "Ergo fragment "), (HANDLE, ""), (BLADE, ""), ("Consume_", ""),
    ("Collection_", ""), ("Gesture_", ""), ("SlaveArm_", ""), ("Epic_", ""), ("", "")];
const CATEGORIES: [(&str, &[&str]); 9] = [("Weapon handles", &[HANDLE]), ("Weapon blades", &[BLADE]), ("Legion arms", &["SlaveArm_"]), ("Amulets", &["AC_"]),
    ("Defense parts", &["part_"]), ("Consumables", &["Consume_", "goldTree_", "Drop_"]), ("Costumes", &["Costume_", "HatCostume_", "Head_", "Mask_"]),
    ("Gestures", &["Gesture_"]), ("Upgrade materials", &["Reinforce_", "Quartz", "Handle_", "Monad_", "Grinder_", "Exchange_"])];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/lies-of-p/items.json")))
}

/// {"stargazers": [[code, spot]...], "bosses": [[spot, name]...]}
fn world() -> &'static Value {
    static TABLE: OnceLock<Table> = OnceLock::new();
    &TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/lies-of-p/world.json"))).0
}

fn boss_name(spot: &str) -> Option<&'static str> {
    crate::js::list(&world()["bosses"]).iter().find(|row| row[0] == spot).map(|row| row[1].text())
}

/// "ThrowGrenade_Fire" is "Throw Grenade Fire".
fn spaced(text: &str) -> String {
    let mut out = String::new();
    let mut last = ' ';
    for letter in text.chars() {
        if last.is_ascii_lowercase() && letter.is_ascii_uppercase() {
            out.push(' ');
        }
        out.push(if letter == '_' { ' ' } else { letter });
        last = letter;
    }
    out
}

/// A readable name from a code name: Consume_Throw_Granade_Fire is "Throw Grenade Fire".
fn nice(code: &str) -> String {
    if let Some((_, name)) = NAMES.iter().find(|name| name.0 == code) {
        return name.to_string();
    }
    let (start, word) = WORDS.iter().find(|(start, _)| code.starts_with(start)).unwrap();
    let text = spaced(&format!("{word}{}", &code[start.len()..]).replace("Granade", "Grenade"));
    let mut letters = text.chars();
    let first: String = letters.next().into_iter().flat_map(char::to_uppercase).collect();
    (first + letters.as_str()).trim().into()
}

fn category(code: &str) -> &'static str {
    let known = table().rows().find(|(_, codes)| codes.iter().any(|known| known == code)).map(|(category, _)| category);
    let named = || CATEGORIES.iter().find(|(_, starts)| starts.iter().any(|start| code.starts_with(start))).map(|(category, _)| *category);
    known.or_else(named).unwrap_or("Key items and collectibles")
}

fn single(category: &str) -> bool {
    SINGLE.contains(&category)
}

fn level_max(blade: &str) -> u32 {
    if BOSS_WEAPONS.contains(&blade.replace(BLADE, "").as_str()) { 5 } else { 10 }
}

/// "ELEquipSlotType::E_NONE" is "E_NONE".
fn choice(value: &str) -> &str {
    value.rsplit("::").next().unwrap_or(value)
}

fn is_worn(entry: &Props) -> bool {
    choice(entry.text("EquipItemSlotType")) != NOT_WORN
}

/// On the belt or in the bag of quick items.
fn quick(entry: &Props) -> bool {
    let slot = |name: &str| entry.get(name).is_some() && entry.number(name) >= 0.0;
    slot("UseItemSlotIndexFirst") || slot("UseItemSlotIndexSecond") || !["", "None"].contains(&choice(entry.text("AssistUseItemSlotType")))
}

fn save_file(path: &Path) -> Result<PathBuf> {
    if path.is_dir() {
        let save = |name: &str| {
            let name = name.to_lowercase();
            name.starts_with("ue4savegame.") && name.ends_with(".sav") && name.len() > "ue4savegame..sav".len()
        };
        let mut found: Vec<PathBuf> = files::entries(path)?.into_iter().filter(|entry| entry.file && save(&entry.name)).map(|entry| entry.path).collect();
        found.sort();
        return found.into_iter().next().ok_or_else(|| Error::new("No ue4savegame file here: choose the decrypted Lies of P character save."));
    }
    if !path.is_file() {
        bail!("{} does not exist.", path.display());
    }
    Ok(path.into())
}

fn read(path: &Path) -> Result<(PathBuf, Save)> {
    let path = save_file(path)?;
    let save = Save::read(&files::read(&path)?).map_err(|error| Error::new(format!("{} cannot be read: {error}", files::name_of(&path))))?;
    if save.class.value.ends_with("LAccountSaveGame") {
        bail!("This is the account save. Open the character save (SaveData1Character1).");
    }
    if save.props.props("CharacterSaveData").is_none() {
        bail!("This is not a Lies of P character save.");
    }
    Ok((path, save))
}

/// Where the items are: what the page shows, and the name in the save.
const PLACES: [(&str, &str); 2] = [("", "PlayerItems"), ("Storage", "LockerItems")];

fn all_items(character: &Props) -> impl Iterator<Item = &Props> {
    PLACES.iter().filter_map(|(_, name)| character.props("CharacterItem").map(|items| items.structs(name))).flatten()
}

fn inventory(character: &Props) -> Vec<Value> {
    let mut inventory = Vec::new();
    let Some(items) = character.props("CharacterItem") else { return inventory };
    for (place, list) in PLACES {
        for (index, entry) in items.structs(list).enumerate() {
            let (code, second, weapon) = (entry.text("FirstCodeName"), entry.text("SecondCodeName"), entry.flag("bIsWeapon"));
            let category = if weapon { "Weapons" } else { category(code) };
            let mut name = nice(code);
            if weapon && second.replace(BLADE, HANDLE) != code {
                name = format!("{} (handle: {name})", nice(second));
            }
            let (stack, worn, quantity) = (!single(category) && code != "Consume_giveup", is_worn(entry), entry.number("Count") as i64);
            let held = worn || quick(entry);
            let mut item = json!({ "ref": format!("{}:{index}:{}", if place.is_empty() { "Bag" } else { place }, entry.number("UniqueId")), "id": code, "name": name,
                "category": category, "quantity": quantity, "max": if stack { quantity.max(QUANTITY_MAX) } else { 1 }, "editable": stack,
                "removable": !worn && category != "Gestures", "code": if weapon { format!("{code} + {second}") } else { code.into() } });
            item["place"] = if place.is_empty() { BAG } else { BOX }.into();
            if !place.is_empty() {
                item["where"] = place.into();
            }
            let kept = category == "Gestures" || code == "Consume_giveup" || code.starts_with("Consume_Rechargeable");
            item["movable"] = (!held && !kept).into();
            item["replaceable"] = (!held && !kept).into();
            if held {
                item["worn"] = true.into();
                item["note"] = if worn { "Worn" } else { "Quick item" }.into();
            }
            if weapon || code.starts_with(BLADE) {
                let level = entry.number(if weapon { "SecondReinforceLevel" } else { "ReinforceLevel" }) as u32;
                item["level"] = level.into();
                item["levelMax"] = level.max(level_max(if weapon { second } else { code })).into();
            }
            inventory.push(item);
        }
    }
    inventory
}

fn spots<'a>(props: &'a Props, name: &str) -> Vec<&'a Props> {
    props.props("SpotSaveData").map(|spots| spots.structs(name).collect()).unwrap_or_default()
}

fn place_name(code: &str) -> String {
    spaced(code.strip_prefix("LD_").unwrap_or(code)).replace("Cathrdal", "Cathedral")
}

fn panels(props: &Props) -> [Value; 2] {
    let found = spots(props, "TeleportObjectSpotList");
    let lamps = crate::js::list(&world()["stargazers"]).iter().map(|row| {
        let code = row[0].text();
        toggle(code, &place_name(code), found.iter().rev().find(|spot| spot.text("TeleportObjectCodeName") == code).is_some_and(|spot| spot.flag("TorsionCoilActivate")))
    }).collect();
    let bosses = spots(props, "BossRoomSpotList").into_iter().map(|spot| {
        let id = spot.text("SpotUniqueID");
        toggle(id, &boss_name(id).map_or_else(|| id.replace("BossRoom-", "").replace('_', " "), String::from), spot.flag("BossIsDead"))
    }).collect();
    [panel("stargazers", "Stargazers", lamps, "A repaired Stargazer can be used for fast travel."),
        panel("bosses", "Bosses defeated", bosses, "Untick a boss to fight it again. Bosses not met yet are not listed.")]
}

pub fn inspect(path: &Path) -> Result {
    let (path, save) = read(path)?;
    let character = save.props.props("CharacterSaveData").unwrap();
    let mut fields = Vec::new();
    for (name, key) in STATS {
        if let Some(stat) = character.structs("FirstStatSimpleList").find(|stat| choice(stat.text("StatType")) == name) {
            fields.push(field(key, stat.number("StatData") as i64, "Attributes", 0, 99));
        }
    }
    let level = character.number("PlayerLevel") as i64;
    let shown = crate::js::merge(&field("Level", level, "Attributes", 0, 0xFFFF_FFFF), json!({ "editable": false, "base": -LEVEL_BASE }));
    fields.push(noted(shown, "Follows the points spent (sum + 10)."));
    for (key, label, name, highest, note) in NUMBERS {
        let value = character.number(name) as i64;
        let shown = labeled(field(key, value, "Character", 0, highest.max(value)), label);
        let shown = if key == "NG+" { endless(shown, 10) } else { shown };
        fields.push(if note.is_empty() { shown } else { noted(shown, note) });
    }
    let played = character.number("CharacterPlayTime") as i64;
    fields.push(labeled(time_field("PlayTime", played, "Character"), "Play time"));
    let catalog = catalog();
    Ok(json!({ "editor": "lies-of-p", "characters": [{ "id": "0", "file": files::name_of(&path),
        "name": character.text("CharacterName"), "fields": fields, "inventory": inventory(character),
        "canAdd": catalog.as_object().unwrap().keys().collect::<Vec<_>>(), "separateCopies": SINGLE, "panels": panels(&save.props),
        "places": [place(BAG, "Inventory", 0), place(BOX, "Storage", 0)], "groups": catalog.as_object().unwrap().keys().map(|category| [category]).collect::<Vec<_>>(),
        "about": [["Play time", hours(played)], ["Deaths", (character.number("YouDieCount") as i64).to_string()]],
        "warnings": ["The attributes are the points added to the starting combo: the game stops at 99 with them."] }] }))
}

// ---- Changes ----

fn set_number(character: &mut Props, name: &str, value: i64) {
    if !character.set(name, value.into()) {
        // The game leaves out a value that is still at zero.
        let after = character.0.iter().position(|prop| prop.name.value == "PlayerLevel").unwrap_or(0);
        character.insert_int(after, name, value);
    }
}

fn text(value: &str) -> Data {
    Data::Text(value.into())
}

fn no_storage() -> Error {
    Error::new("This save has no storage yet: open it once in the game first.")
}

fn new_entry(character: &mut Props, list: &str, (first, second, weapon): (&str, &str, bool), level: i64, quantity: i64) -> Result<()> {
    let highest = all_items(character).map(|entry| entry.number("UniqueId") as i64).max().unwrap_or(0);
    let entries: Vec<&Props> = character.props("CharacterItem").map(|items| items.structs("PlayerItems").collect()).unwrap_or_default();
    let model = entries.iter().find(|entry| !is_worn(entry)).or(entries.first()).ok_or_else(|| Error::new("This save has no item yet: play a little first."))?;
    let mut entry = Props::clone(model);
    for (name, value) in [("UniqueId", highest + 1), ("UniqueId_ComplexUnit", -1), ("UseItemSlotIndexFirst", -1), ("UseItemSlotIndexSecond", -1), ("Count", quantity),
        ("CurrentInfoNoticeCount", 0), ("SharpnessPoint", 10000), ("ReinforceLevel", if weapon { 0 } else { level }), ("SecondReinforceLevel", if weapon { level } else { 0 }),
        ("PulseRechargedCount", 0), ("HandleCorrectionLevel_Motivity", 0), ("HandleCorrectionLevel_Technique", 0), ("HandleCorrectionLevel_Advance", 0), ("Ammo_Current", 0)] {
        entry.set(name, value.into());
    }
    for (name, value) in [("FirstCodeName", first), ("SecondCodeName", second), ("EquipItemSlotType", "ELEquipSlotType::E_NONE"),
        ("AssistUseItemSlotType", "ELAssistUseItemSlotType::None")] {
        entry.set(name, text(value));
    }
    entry.set("bIsWeapon", Data::Bool(weapon));
    entry.set("bRechargedPulse", Data::Bool(false));
    character.props_mut("CharacterItem").and_then(|items| items.list_mut(list)).ok_or_else(no_storage)?.push(Data::Props(entry));
    Ok(())
}

fn add(character: &mut Props, item: &Value, done: &mut Vec<String>) -> Result<()> {
    let (code, category) = (item.key("id").text(), item.key("category").text());
    let catalog = catalog();
    let Some(offered) = crate::js::list(catalog.key(category)).iter().find(|row| row["id"] == code) else { bail!("Unknown item {code}.") };
    let (stack, weapon, name) = (!single(category), category == "Weapons", nice(code));
    let quantity = if stack { clamp_or(item.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")? } else { 1 };
    let copies = if stack { 1 } else { clamp_or(item.key("copies"), 1, 1, COPIES_MAX, "Copies")? };
    let to_box = item.key("to").text() == BOX;
    let (list, place) = if to_box { ("LockerItems", " in the storage") } else { ("PlayerItems", "") };
    let level = clamp_or(item.key("level"), 0, 0, offered.key("levelMax").as_i64().unwrap_or(0), &format!("Upgrade of {name}"))?;
    if stack {
        let held = character.props_mut("CharacterItem").and_then(|items| items.structs_mut(list).find(|entry| entry.text("FirstCodeName") == code));
        if let Some(entry) = held {
            let quantity = more(entry.number("Count") as i64, quantity);
            entry.set("Count", quantity.into());
            done.push(format!("{name} x{quantity}{place}"));
            return Ok(());
        }
    }
    let blade = if weapon { code.replace(HANDLE, BLADE) } else { "None".into() };
    for _ in 0..copies {
        new_entry(character, list, (code, &blade, weapon), level, quantity)?;
    }
    done.push(format!("{}{place}", added(&name, stack.then_some(quantity), copies)));
    Ok(())
}

/// "Bag:12:340" → the list, the place and the item, if it is still the same.
fn at<'a>(character: &'a mut Props, reference: &str) -> Result<(&'static str, usize, &'a mut Props)> {
    let parts: Vec<&str> = reference.split(':').collect();
    let [place, index, unique] = parts[..] else { return gone() };
    let Some((_, list)) = PLACES.iter().find(|(name, _)| *name == if place == "Bag" { "" } else { place }) else { return gone() };
    let Ok(index) = index.parse::<usize>() else { return gone() };
    let entry = character.props_mut("CharacterItem").and_then(|items| items.structs_mut(list).nth(index));
    match entry.filter(|entry| entry.number("UniqueId").to_string() == unique) { Some(entry) => Ok((list, index, entry)), None => gone() }
}

fn change_items(character: &mut Props, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (reference, quantity) in each(changes, "quantities") {
        let (.., entry) = at(character, reference)?;
        let code = entry.text("FirstCodeName").to_string();
        if entry.flag("bIsWeapon") || single(category(&code)) {
            bail!("The quantity of {} cannot change.", nice(&code));
        }
        let quantity = clamp(quantity, 1, QUANTITY_MAX, "Quantity")?;
        entry.set("Count", quantity.into());
        done.push(format!("{} x{quantity}", nice(&code)));
    }
    for (reference, level) in each(changes, "levels") {
        let (.., entry) = at(character, reference)?;
        let weapon = entry.flag("bIsWeapon");
        let blade = entry.text(if weapon { "SecondCodeName" } else { "FirstCodeName" }).to_string();
        if !blade.starts_with(BLADE) {
            bail!("{} cannot be upgraded.", nice(&blade));
        }
        let level = clamp(level, 0, level_max(&blade).into(), &format!("Upgrade of {}", nice(&blade)))?;
        entry.set(if weapon { "SecondReinforceLevel" } else { "ReinforceLevel" }, level.into());
        done.push(format!("{} +{level}", nice(&blade)));
    }
    for (reference, new) in each(changes, "replace") {
        let (.., entry) = at(character, reference)?;
        let (old, weapon) = (nice(entry.text("FirstCodeName")), entry.flag("bIsWeapon"));
        let old_category = if weapon { "Weapons" } else { category(entry.text("FirstCodeName")) };
        let (code, new_category) = (new.key("id").text(), new.key("category").text());
        if is_worn(entry) || quick(entry) {
            return worn(&old);
        }
        let catalog = catalog();
        let Some(offered) = crate::js::list(catalog.key(new_category)).iter().find(|row| row["id"] == code) else { bail!("Unknown item {code}.") };
        check_group(&[&[old_category]], (&old, old_category), (&nice(code), new_category))?;
        let level = clamp_or(new.key("level"), 0, 0, offered.key("levelMax").as_i64().unwrap_or(0), &format!("Upgrade of {}", nice(code)))?;
        entry.set("FirstCodeName", text(code));
        if weapon {
            entry.set("SecondCodeName", text(&code.replace(HANDLE, BLADE)));
        }
        entry.set(if weapon { "SecondReinforceLevel" } else { "ReinforceLevel" }, level.into());
        done.push(replaced(&old, &nice(code)));
    }
    let mut removed = Vec::new();
    for (reference, to_box) in moves(changes)? {
        let (list, index, entry) = at(character, reference)?;
        let name = nice(entry.text("FirstCodeName"));
        if (list == "LockerItems") == to_box {
            continue;
        }
        if is_worn(entry) || quick(entry) {
            return worn(&name);
        }
        let entry = entry.clone();
        let stack = !entry.flag("bIsWeapon") && !single(category(entry.text("FirstCodeName")));
        let target = character.props_mut("CharacterItem").ok_or_else(no_storage)?;
        let other = if to_box { "LockerItems" } else { "PlayerItems" };
        let held = target.structs_mut(other).find(|held| stack && held.text("FirstCodeName") == entry.text("FirstCodeName"));
        if let Some(held) = held {
            let quantity = more(held.number("Count") as i64, entry.number("Count") as i64);
            held.set("Count", quantity.into());
        } else {
            target.list_mut(other).ok_or_else(no_storage)?.push(Data::Props(entry));
        }
        removed.push((list, index));
        done.push(moved(&name, to_box, "storage"));
    }
    for reference in list(changes, "remove") {
        let (list, index, entry) = at(character, &reference.string())?;
        let name = nice(entry.text("FirstCodeName"));
        if is_worn(entry) {
            return worn(&name);
        }
        if !removed.contains(&(list, index)) {
            removed.push((list, index));
            done.push(format!("{name} removed"));
        }
    }
    removed.sort_unstable_by(|a, b| b.cmp(a));
    for (list, index) in removed {
        character.props_mut("CharacterItem").and_then(|items| items.list_mut(list)).unwrap().remove(index);
    }
    list(changes, "add").iter().try_for_each(|item| add(character, item, done))
}

fn change_world(props: &mut Props, panels: &Value, done: &mut Vec<String>) -> Result<()> {
    if !touches(panels, &["stargazers", "bosses"]) {
        return Ok(());
    }
    let Some(spots) = props.props_mut("SpotSaveData") else { bail!("This save has no world yet: play a little first.") };
    for (code, value) in each(panels, "stargazers") {
        let Some(place) = crate::js::list(&world()["stargazers"]).iter().find(|row| row[0] == code) else { bail!("Unknown entry {code}.") };
        let (known, repaired) = (spots.structs("TeleportObjectSpotList").any(|spot| spot.text("TeleportObjectCodeName") == code), on(value));
        if !known {
            if !repaired {
                continue;
            }
            let model = spots.structs("TeleportObjectSpotList").find(|spot| spot.flag("TorsionCoilActivate"));
            let mut spot = model.cloned().ok_or_else(|| Error::new("Repair one Stargazer in the game first: the editor copies its format."))?;
            spot.set("TeleportObjectCodeName", text(code));
            spot.set("SpotUniqueID", text(place[1].text()));
            spots.list_mut("TeleportObjectSpotList").unwrap().push(Data::Props(spot));
        }
        let spot = spots.structs_mut("TeleportObjectSpotList").find(|spot| spot.text("TeleportObjectCodeName") == code).unwrap();
        spot.set("TorsionCoilActivate", Data::Bool(repaired));
        spot.set("StargazerType", text(if repaired { "ELStargazerType::E_ACTIVE_IDLE" } else { "ELStargazerType::E_NONE" }));
        spot.set("PropData", i64::from(repaired).into());
        done.push(format!("{}: {}", place_name(code), if repaired { "repaired" } else { "broken" }));
    }
    for (key, value) in each(panels, "bosses") {
        let dead = on(value);
        let Some(room) = spots.structs_mut("BossRoomSpotList").filter(|spot| spot.text("SpotUniqueID") == key).last() else { bail!("Unknown entry {key}.") };
        room.set("BossIsDead", Data::Bool(dead));
        let fighters: Vec<String> = match room.get("DefaultActorSpawnableList") {
            Some(Data::List(names)) => names.iter().filter_map(|name| if let Data::Text(name) = name { Some(name.value.clone()) } else { None }).collect(),
            _ => Vec::new(),
        };
        // The boss itself has its own entry, dead and gone once defeated.
        for fighter in spots.structs_mut("NpcSpotList").filter(|spot| fighters.iter().any(|name| name == spot.text("SpotUniqueID"))) {
            fighter.set("IsDeadState", Data::Bool(dead));
            fighter.set("ActorSpawnable", Data::Bool(!dead));
        }
        done.push(format!("{}: {}", boss_name(key).unwrap_or(key), if dead { "defeated" } else { "alive" }));
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (path, mut save) = read(path)?;
    let mut done = Vec::new();
    let character = save.props.props_mut("CharacterSaveData").unwrap();
    let mut stats_changed = false;
    for (key, value) in each(changes, "fields") {
        let stat = STATS.iter().find(|stat| stat.1 == key);
        if let Some(stat) = stat.and_then(|(name, _)| character.structs_mut("FirstStatSimpleList").find(|stat| choice(stat.text("StatType")) == *name)) {
            let value = clamp(value, 0, 99, key)?;
            stat.set("StatData", value.into());
            stats_changed = true;
            done.push(format!("{key} = {value}"));
        } else if key == "PlayTime" {
            let value = clamp(value, 0, LONGEST, "Play time")?;
            set_number(character, "CharacterPlayTime", value);
            done.push(format!("Play time = {}", hours(value)));
        } else if let Some((_, label, name, highest, _)) = NUMBERS.iter().find(|number| number.0 == key) {
            let value = clamp(value, 0, *highest, label)?;
            set_number(character, name, value);
            done.push(format!("{label} = {value}"));
        }
    }
    if stats_changed {
        let level = character.structs("FirstStatSimpleList").map(|stat| stat.number("StatData") as i64).sum::<i64>() + LEVEL_BASE;
        set_number(character, "PlayerLevel", level);
        done.push(format!("Level = {level}"));
    }
    change_world(&mut save.props, changes.key("panels"), &mut done)?;
    change_items(save.props.props_mut("CharacterSaveData").unwrap(), changes, &mut done)?;
    let data = save.write();
    Save::read(&data)?; // the edited save must still read
    write(&path, &data)?;
    Ok(json!({ "written": [files::name_of(&path)], "changes": done }))
}

pub fn catalog() -> Value {
    let mut out = serde_json::Map::from_iter([("Weapons".to_string(), json!([]))]);
    let mut weapons = Vec::new();
    for (category, codes) in table().rows() {
        let mut rows = Vec::new();
        for code in codes.iter().map(Js::text) {
            rows.push(offer(code, &nice(code), if code.starts_with(BLADE) { level_max(code) } else { 0 }, false));
            if code.starts_with(HANDLE) {
                weapons.push(offer(code, &nice(code), level_max(&code.replace(HANDLE, BLADE)), false));
            }
        }
        out.insert(category.into(), rows.into());
    }
    out.insert("Weapons".into(), weapons.into());
    out.into()
}
