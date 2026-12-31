//! Small saves made from nothing, with the parts the editors read.
use super::*;
use serde_json::{json, Value};

fn text(out: &mut Vec<u8>, text: &str) { out.extend((text.len() as u16).to_le_bytes()); out.extend(text.as_bytes()); }

fn numbers(out: &mut Vec<u8>, all: &[u32]) { for one in all { out.extend(one.to_le_bytes()) } }

fn read(folder: &Path, file: &str) -> Vec<u8> { std::fs::read(folder.join(file)).unwrap() }

// ---- Dying Light ----

fn item(out: &mut Vec<u8>, id: u32, name: &str, count: i32, lasts: f32, upgrades: &[&str]) {
    numbers(out, &[id]);
    text(out, name);
    text(out, "None");
    out.extend([0; 12]);
    out.extend(count.to_le_bytes());
    out.extend(lasts.to_le_bytes());
    out.extend([0; 8]);
    numbers(out, &[u32::MAX, upgrades.len() as u32]);
    for upgrade in upgrades { text(out, upgrade) }
    out.extend([0, 0, 0xFF, 0xFF, 0xFF, 0xFF]);
}

fn first() -> Vec<u8> {
    let mut player = vec![7; 9];
    for money in [500, 20] {
        numbers(&mut player, &[12, 1]);
        item(&mut player, 100, "Melee_MacheteAGen", -1, 50.0, &["None", "None"]);
        numbers(&mut player, &[1, 0, 200, 1]);
        item(&mut player, 200, "Craft_Alcohol", 5, -1.0, &[]);
        numbers(&mut player, &[2, 1, 43, 60, 9, 1, 3, 33, money, 0, 40]);
    }
    player.extend([9; 5]);
    text(&mut player, "Legend");
    player.extend([1, 0, 4, 0]);
    player.extend([0; 8]);
    numbers(&mut player, &[1000, 4, 1]);
    text(&mut player, "StunAttacks");
    player.extend([1, 0, 0, 0, 0, 0, 0]);
    numbers(&mut player, &[5, 1]);
    text(&mut player, "StunAttacks_skill");
    player.extend([1, 0, 6, 0, 0, 0]);
    let mut out = vec![0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 1, 0, 0, 0, 0x40, 0, 0, 0, 20, 0, 0, 0];
    let mut summary = Vec::new();
    text(&mut summary, "Legend");
    numbers(&mut summary, &[4]);
    for (kind, part) in [(101, summary), (102, player)] {
        numbers(&mut out, &[kind, part.len() as u32 + 4, part.len() as u32]);
        out.extend(part);
    }
    out.extend(b"the end");
    out
}

#[test]
fn the_first_game_keeps_its_sizes() {
    let folder = tests_folder("dying-light");
    let file = folder.join("save_coop_0.sav");
    // As the PC writes it.
    std::fs::write(&file, store(&first(), true).unwrap()).unwrap();
    let shown = one::inspect(&folder).unwrap();
    assert_eq!(shown["characters"].as_array().unwrap().len(), 2);
    let changes = json!({ "character": "0", "fields": { "money": 999_999_999, "Legend": 250 }, "quantities": { "2.0": 777 }, "add": [{ "id": "Craft_Upgrade_DamL2DurL2BalL2_Clicker", "quantity": 9, "copies": 2 }], "remove": ["0.0"], "panels": { "legend": { "LegendSkill_MaxHealth": 1000 }, "plans": { "all": 1 }, "weapons": { "ammo": 1 } } });
    one::apply(&folder, &changes).unwrap();
    let (_, content, packed) = load(&folder).unwrap();
    assert!(packed && content.ends_with(b"the end"));
    let after = one::inspect(&folder).unwrap();
    let (bag, stash) = (&after["characters"][0], &after["characters"][1]);
    assert_eq!(bag["fields"][0]["value"], 999_999_999);
    assert_eq!(bag["fields"][1]["value"], 250);
    assert_eq!(bag["inventory"].as_array().unwrap().len(), 3);
    assert_eq!(bag["inventory"][0]["quantity"], 777);
    assert_eq!(stash["inventory"].as_array().unwrap().len(), 2);
    one::apply(&folder, &json!({ "character": "1", "panels": { "weapons": { "tough": 1, "modded": 1 } } })).unwrap();
    let last = one::inspect(&folder).unwrap();
    assert!(last["characters"][1]["presets"].as_array().unwrap().iter().all(|one| one["id"] != "tough" && one["id"] != "modded"));
    let legend = last["characters"][0]["panels"].as_array().unwrap().iter().find(|one| one["id"] == "legend").unwrap()["entries"].as_array().unwrap().iter().find(|one| one["key"] == "LegendSkill_MaxHealth").unwrap()["value"].clone();
    assert_eq!(legend, 1000);
    // The other games are refused with a reason.
    assert!(two::two::inspect(&folder).is_err());
}

// ---- Dying Light 2 and The Beast ----

type Fields<'a> = &'a [(&'a str, u8)];

fn described(classes: &[(&str, Fields)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (index, (name, fields)) in classes.iter().enumerate() {
        let mut class = Vec::new();
        numbers(&mut class, &[index as u32, 0, 0]);
        text(&mut class, name);
        numbers(&mut class, &[fields.len() as u32]);
        for (field, kind) in *fields { text(&mut class, field); class.extend([*kind, 0]) }
        out.extend(b"SGDd");
        numbers(&mut out, &[1, class.len() as u32]);
        out.extend(class);
    }
    out
}

fn object(address: u64, class: u32, fields: &[Vec<u8>]) -> Vec<u8> {
    let mut object = address.to_le_bytes().to_vec();
    numbers(&mut object, &[class, 0]);
    object.extend(fields.concat());
    let mut out = b"SGDs".to_vec();
    numbers(&mut out, &[1, object.len() as u32]);
    out.extend(object);
    out
}

fn u16s(value: u16) -> Vec<u8> { value.to_le_bytes().to_vec() }
fn u32s(value: u32) -> Vec<u8> { value.to_le_bytes().to_vec() }
fn named(name: &str) -> Vec<u8> { let mut out = Vec::new(); text(&mut out, name); out }
fn choice(name: &str) -> Vec<u8> { let mut out = u32s(0); text(&mut out, name); out }
fn held(all: &[u64]) -> Vec<u8> { let mut out = u32s(all.len() as u32); for one in all { out.extend(one.to_le_bytes()) } out }

/// A part, held by the sizes that surround it in a save.
fn part(out: &mut Vec<u8>, classes: &[(&str, Fields)], objects: &[Vec<u8>]) {
    let (classes, objects) = (described(classes), objects.concat());
    let mut inner = b"SGDD".to_vec();
    numbers(&mut inner, &[1, classes.len() as u32]);
    inner.extend(classes);
    inner.extend(b"SGDm");
    numbers(&mut inner, &[1, 8]);
    inner.extend([0; 8]);
    inner.extend(b"SGDS");
    numbers(&mut inner, &[1, objects.len() as u32]);
    inner.extend(objects);
    let size = inner.len() as u32;
    // One size counts nine bytes more, and the two others stop with the part.
    numbers(out, &[size + 24 + 9]);
    out.extend([0; 15]);
    numbers(out, &[size + 5]);
    out.push(0);
    numbers(out, &[size]);
    out.extend(inner);
    out.extend([0xEE; 9]);
}

fn second(version: u32) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0];
    numbers(&mut out, &[0x23, version]);
    out.resize(0x37, 1);
    numbers(&mut out, &[0]);
    out.extend([1; 60]);
    let id = |address: u64, number: u32, name: &str| object(address, 4, &[u32s(number), named(name)]);
    let item = |address: u64, id: u64, bullet: u64, mods: &[u64], count: u32, lasts: f32| object(address, 3, &[u16s(u16::MAX), vec![1], id.to_le_bytes().to_vec(), bullet.to_le_bytes().to_vec(), held(mods), u32s(0xABCD_0000), u32s(count), lasts.to_le_bytes().to_vec(), u32s(0)]);
    let container = |address: u64, kind: &str, sub: &str, items: &[u64]| object(address, 2, &[choice(kind), choice(sub), held(items)]);
    part(&mut out, &[
        ("Savegame::Inventory::State", &[("m_InventoryGroups", 0x56), ("m_MapId", 5)]),
        ("Savegame::Inventory::Group", &[("m_Type", 0x14), ("m_ItemContainers", 0x56), ("m_Collectables", 0x56), ("m_Cash", 5)]),
        ("Savegame::Inventory::ItemContainer", &[("m_Type", 0x14), ("m_SubType", 0x14), ("m_Items", 0x56)]),
        ("Savegame::Inventory::Item", &[("m_SlotId", 3), ("m_IsVisited", 0x0B), ("m_Id", 0x55), ("m_BulletId", 0x55), ("m_Mods", 0x56), ("m_Seed", 5), ("m_Count", 5), ("m_Condition", 9), ("m_RepairsDone", 5)]),
        ("Savegame::Inventory::ItemId", &[("m_Id", 5), ("m_NameId", 0x0C)]),
        ("Savegame::Inventory::BaseItem::Mod", &[("m_Id", 0x55), ("m_Condition", 9)]),
    ], &[
        object(0x1000, 0, &[held(&[0x1100, 0x1200]), u32s(3)]),
        object(0x1100, 1, &[choice("Main"), held(&[0x1300, 0x1400]), held(&[0x1500]), u32s(12)]),
        object(0x1200, 1, &[choice("Storage"), held(&[]), held(&[]), u32s(0)]),
        container(0x1300, "Main", "Other", &[0x1600]),
        container(0x1400, "Items", "Unknown", &[0x1700]),
        id(0x1500, 9, "Craftplan_Lockpick"),
        item(0x1700, 0x1800, 0x1900, &[], 5, -1.0),
        id(0x1800, 50, "Craft_Alcohol"),
        id(0x1900, u32::MAX, "None"),
        item(0x1600, 0x1A00, 0x1B00, &[0x1C00], 1, 80.0),
        id(0x1A00, 60, "wpn_1hs_mach_c_fpp_r24"),
        id(0x1B00, u32::MAX, "None"),
        object(0x1C00, 5, &[0x1D00u64.to_le_bytes().to_vec(), vec![1; 4]]),
        id(0x1D00, 70, "ShockMod"),
    ]);
    part(&mut out, &[
        ("Savegame::SkillsState", &[("m_Skills", 0x56), ("m_Buffs", 0x56)]),
        ("Skills::SkillInstance", &[("m_NameId", 0x0C), ("m_SkillLevel", 3), ("m_SkillSlot", 2)]),
        ("Buffs::BuffInstance", &[("m_NameId", 0x0C), ("m_StackCount", 3)]),
    ], &[object(0x2000, 0, &[held(&[0x2100]), held(&[0x2200])]), object(0x2100, 1, &[named("height_jump"), u16s(1), vec![0]]), object(0x2200, 2, &[named("height_jump_skill"), u16s(1)])]);
    part(&mut out, &[
        ("Savegame::ProgressionState", &[("m_Buckets", 0x56)]),
        ("Savegame::ProgressionState::Bucket", &[("m_Type", 0x14), ("m_Level", 6), ("m_Points", 8)]),
    ], &[object(0x3000, 0, &[held(&[0x3100])]), object(0x3100, 1, &[choice("Combat"), u32s(2), 5000u64.to_le_bytes().to_vec()])]);
    let size = out.len() as u32 - 0x3B;
    out[0x37..0x3B].copy_from_slice(&size.to_le_bytes());
    out
}

#[test]
fn the_other_games_keep_their_order() {
    for (version, file, inspect, apply, weapon) in [(137, "save_main_0.sav", two::two::inspect as fn(&Path) -> Result, two::two::apply as fn(&Path, &Value) -> Result, "wpn_1hs_axe_a_fpp_Exotic"), (204, "save_ft_0.sav", two::beast::inspect, two::beast::apply, "dlc_ft_WPN_1HS_MACH_P_r15")] {
        let folder = tests_folder(file);
        std::fs::write(folder.join(file), second(version)).unwrap();
        let before = inspect(&folder).unwrap();
        assert_eq!(before["characters"][0]["fields"][1]["value"], 2);
        apply(&folder, &json!({ "character": "main", "fields": { "money": 1_000_000, "Combat": 17 }, "quantities": { (0x1700).to_string(): 99 }, "add": [{ "id": weapon, "copies": 2 }], "panels": { "found": { "plans": 1 }, "skills": { "double_jump": 1 }, "moves": { "run_faster": 8 }, "weapons": { "tough": 1 } } })).unwrap();
        let after = inspect(&folder).unwrap();
        let bag = &after["characters"][0];
        assert_eq!((&bag["fields"][0]["value"], &bag["fields"][1]["value"]), (&json!(1_000_000), &json!(17)));
        let items = bag["inventory"].as_array().unwrap();
        assert_eq!(items.len(), 4);
        assert_eq!(items.iter().filter(|item| item["id"].as_str().unwrap().eq_ignore_ascii_case(weapon)).count(), 2);
        assert!(items.iter().any(|item| item["quantity"] == 99));
        let ticked = |panel: &str, key: &str| bag["panels"].as_array().unwrap().iter().find(|one| one["id"] == panel).unwrap()["entries"].as_array().unwrap().iter().find(|one| one["key"] == key).unwrap()["value"].clone();
        assert_eq!((ticked("skills", "double_jump"), ticked("moves", "run_faster"), ticked("found", "plans")), (json!(1), json!(8), json!(1)));
        apply(&folder, &json!({ "character": "main", "remove": [(0x1600).to_string()] })).unwrap();
        assert_eq!(inspect(&folder).unwrap()["characters"][0]["inventory"].as_array().unwrap().len(), 3);
        assert_eq!(read(&folder, file).len() as u32, 0x3B + u32::from_le_bytes(read(&folder, file)[0x37..0x3B].try_into().unwrap()));
    }
}
