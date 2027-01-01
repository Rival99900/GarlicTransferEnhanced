//! Saves built here, with only what the editors read: no save of a player is
//! kept with the sources.
use super::engine::{boolean, enumeration, list, signed, text, unsigned};
use super::*;
use super::seven::wide_hash;

fn class(kind: &str, fields: Vec<(&str, Data)>) -> Data {
    Data::Class(Class::new(kind, fields))
}

fn number(kind: i32, size: u32, value: u64) -> Data {
    Data::Number(kind, size, value)
}

fn float(value: f32) -> Data {
    number(11, 4, value.to_bits().into())
}

fn numbers(kind: i32, size: u32, values: &[i64]) -> Data {
    Data::List(engine::List { kind, size, classes: false, hashes: None, items: values.iter().map(|value| { let mut data = number(kind, size, 0); data.set_int(*value); data }).collect() })
}

/// A folder that goes away with the test.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let folder = std::env::temp_dir().join(format!("gte-resident-evil-{}-{}", std::process::id(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        std::fs::create_dir_all(&folder).unwrap();
        Folder(folder)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Opened { folder: Folder, game: &'static Game, name: &'static str }

impl Opened {
    /// The classes as the roots of a save, encrypted as the game does.
    fn new(game: &'static Game, name: &'static str, roots: Vec<Data>) -> Opened {
        let folder = Folder::new();
        let roots = roots.into_iter().map(|data| engine::Field { name: 1, data }).collect();
        std::fs::write(folder.path().join(name), Save::new(cipher(game.id), roots).write().unwrap()).unwrap();
        Opened { folder, game, name }
    }

    fn sheet(&self) -> Value {
        inspect(self.game, self.folder.path()).unwrap()["characters"][0].clone()
    }

    fn change(&self, mut changes: Value) -> Result {
        changes["character"] = self.name.into();
        apply(self.game, self.folder.path(), &changes)
    }

    /// Does the changes of a button of the sheet, which must all be there after.
    fn press(&self, id: &str) {
        let sheet = self.sheet();
        let preset = crate::js::list(&sheet["presets"]).iter().find(|preset| preset["id"] == id).unwrap_or_else(|| panic!("no button {id}")).clone();
        self.change(preset["changes"].clone()).unwrap();
        let after = self.sheet();
        for (key, value) in each(&preset["changes"], "fields") {
            assert_eq!(field_of(&after, key), *value, "{key}");
        }
        for (at, value) in each(&preset["changes"], "quantities") {
            assert_eq!(item_of(&after, at)["quantity"], *value, "{at}");
        }
    }
}

fn field_of(sheet: &Value, key: &str) -> Value {
    crate::js::list(&sheet["fields"]).iter().find(|field| field["key"] == key).map_or(Value::Null, |field| field["value"].clone())
}

fn item_of(sheet: &Value, at: &str) -> Value {
    crate::js::list(&sheet["inventory"]).iter().find(|item| item["ref"] == at).cloned().unwrap_or(Value::Null)
}

fn named(sheet: &Value, name: &str) -> Vec<Value> {
    crate::js::list(&sheet["inventory"]).iter().filter(|item| item["name"] == name).cloned().collect()
}

// ── Resident Evil 2 ──

fn stock(index: i64, item: i64, weapon: i64, count: i64, worn: bool) -> Data {
    let part = |item: i64, weapon: i64, count: i64| class("app.ropeway.gamemastering.InventoryManager.PrimitiveItem",
        vec![("ItemId", enumeration(item)), ("WeaponId", enumeration(weapon)), ("WeaponParts", enumeration(0)), ("BulletId", enumeration(0)), ("Count", signed(count))]);
    class("app.ropeway.gamemastering.InventoryManager.StockItem",
        vec![("Index", signed(index)), ("DefaultItem", part(item, weapon, count)), ("AdditionalItem", part(0, -1, 1)), ("IsWeaponEquip", boolean(worn))])
}

fn two() -> Opened {
    let stocks = || Data::List(engine::List { kind: 0x11, size: 8, classes: true, hashes: None, items: vec![stock(0, 0, 1, 12, true), stock(1, 15, -1, 30, false), stock(2, 0, -1, 1, false)] });
    let boxes = Data::List(engine::List { kind: 0x11, size: 8, classes: true, hashes: None, items: (0..4).map(|at| stock(at, 0, -1, 1, false)).collect() });
    Opened::new(&RE2, "data001Slot.bin", vec![
        class("app.ropeway.gamemastering.MainFlowManager.GameHeaderSaveData", vec![("SurvivorTypeValue", enumeration(0)), ("ScenarioTypeValue", enumeration(0)), ("CurrentDifficulty", enumeration(1)), ("SaveTimes", signed(12))]),
        class("app.ropeway.GameClock.GameSaveData", vec![("_GameElapsedTime", number(10, 8, 9_000 * SECOND as u64)), ("_DemoSpendingTime", number(10, 8, 1_000 * SECOND as u64)), ("_PauseSpendingTime", number(10, 8, 500 * SECOND as u64))]),
        class("app.ropeway.PlayerManager.GameSaveData", vec![("Pedometer", signed(4000)),
            ("PlayerList", list((0..2).map(|_| Class::new("app.ropeway.PlayerManager.PlayerSaveData", vec![("HP", signed(1200)), ("Poison", boolean(false))])).collect()))]),
        class("app.ropeway.gamemastering.InventoryManager.SaveData", vec![("DataLists", Data::List(engine::List { kind: 0x11, size: 8, classes: true, hashes: None,
            items: vec![class("app.ropeway.gamemastering.InventoryManager.Data", vec![("CurrentSlotSize", signed(8)), ("_CurrentSlotSize", signed(8)), ("Stocks", stocks()), ("_Stocks", stocks())])] }))]),
        class("app.ropeway.gamemastering.ItemLockerManager.GameSaveData", vec![("SaveData", class("app.ropeway.gamemastering.ItemLockerManager.Data", vec![("_Items", boxes)]))]),
    ])
}

#[test]
fn resident_evil_2_changes_a_slot_and_both_copies_of_the_inventory() {
    let save = two();
    let sheet = save.sheet();
    assert_eq!((sheet["name"].text(), sheet["place"].text()), ("Leon", "Slot 1"));
    assert_eq!(field_of(&sheet, "PlayTime"), 7500);
    save.change(json!({ "fields": { "PlayTime": 3600, "Difficulty": 2, "HP1": 999_999_999 }, "add": [{ "id": 1, "category": "Healing", "quantity": 5 }] })).unwrap();
    let after = save.sheet();
    assert_eq!((field_of(&after, "PlayTime"), field_of(&after, "Difficulty"), field_of(&after, "HP1")), (3600.into(), 2.into(), 999_999_999.into()));
    assert_eq!(crate::js::list(&after["inventory"]).iter().filter(|item| item["place"] == BOX).count(), 1);
    save.press("ammo");
    let written = Save::read(&std::fs::read(save.folder.path().join(save.name)).unwrap(), cipher(RE2.id)).unwrap();
    let data = written.find("app.ropeway.gamemastering.InventoryManager.SaveData").unwrap().classes("DataLists").next().unwrap();
    assert_eq!(data.get("Stocks"), data.get("_Stocks"));
    // The equipped weapon stays.
    assert_eq!(item_of(&save.sheet(), "bag0:0")["removable"], false);
}

#[test]
fn a_save_of_another_game_is_refused() {
    let save = two();
    let error = inspect(&RE4, save.folder.path()).unwrap_err().to_string();
    assert!(error.contains("another key"), "{error}");
}

// ── Resident Evil 4 ──

fn four() -> Opened {
    let id = |number: i64| class("chainsaw.ContextID", vec![("_Index", signed(number))]);
    let empty = |kind: &str, extra: Vec<(&str, Data)>| { let mut fields = vec![("ContextID", id(4000)), ("EquipInfos", list(Vec::new())), ("ShortcutInfos", list(Vec::new()))]; fields.extend(extra); class(kind, fields) };
    let inventories = vec![
        empty("chainsaw.InventorySaveData", vec![("InventorySize", class("chainsaw.InventorySize", vec![("CurrInventorySize", enumeration(0))])), ("InventoryItems", list(Vec::new()))]),
        empty("chainsaw.TreasureInventorySaveData", vec![("Items", list(Vec::new()))]),
    ];
    Opened::new(&RE4, "data001Slot.bin", vec![class("chainsaw.GameSaveData", vec![
        ("a", class("chainsaw.InventoryManager.GameSaveData", vec![("PTAS", signed(1000)), ("ItemGetDataList", list(vec![Class::new("chainsaw.ItemGetData", vec![("ItemID", enumeration(274_838_656)), ("IsGet", boolean(false))])])),
            ("InventorySaveDatas", Data::List(engine::List { kind: 0x11, size: 8, classes: true, hashes: None, items: inventories }))])),
        ("b", class("chainsaw.ArmouryManager.GameSaveData", vec![("ArmouryItems", list(Vec::new()))])),
        ("c", class("chainsaw.CampaignManager.GameData", vec![("_CurrentDifficulty", enumeration(20)), ("_SaveCount", signed(9))])),
        ("d", class("chainsaw.GameStatsManager.GameSaveData", vec![("_CurrentChapterStatsHistorySave", list([2_999_600_001, 500_300_007, 500_600_002].map(|time| Class::new("chainsaw.ChapterStats", vec![("_ChapterLapTime", number(10, 8, time))])).to_vec()))])),
    ])])
}

#[test]
fn resident_evil_4_gives_weapons_upgrades_them_and_fills_the_case() {
    let save = four();
    assert_eq!(field_of(&save.sheet(), "PlayTime"), 4000);
    save.change(json!({ "fields": { "PlayTime": 7200, "Money": 5_000_000 }, "add": [{ "id": 274_838_656, "category": "Weapons", "copies": 1 }, { "id": 112_800_000, "category": "Ammo and crafting", "quantity": 50 }, { "id": 120_830_400, "category": "Treasures", "quantity": 3 }, { "id": 122_404_800, "category": "Treasures", "quantity": 1 }] })).unwrap();
    let sheet = save.sheet();
    assert_eq!((field_of(&sheet, "PlayTime"), field_of(&sheet, "Money")), (7200.into(), 5_000_000.into()));
    let red9 = &named(&sheet, "Red9")[0];
    assert_eq!((red9["place"].text(), red9["level"].clone()), (BOX, 0.into()));
    assert_eq!((named(&sheet, "Ruby")[0]["quantity"].clone(), named(&sheet, "Elegant Crown").len()), (3.into(), 1));
    // Every upgrade, then the exclusive one, which the game only allows after them.
    save.change(json!({ "infusions": { red9["ref"].text(): 1 } })).unwrap();
    save.press("ammo");
    let red9 = named(&save.sheet(), "Red9").remove(0);
    assert_eq!((red9["level"].clone(), red9["infusion"].clone(), red9["quantity"].clone()), (4.into(), 1.into(), ENDLESS.into()));
    save.change(json!({ "move": { red9["ref"].text(): BAG } })).unwrap();
    assert_eq!(named(&save.sheet(), "Red9")[0]["place"], BAG);
    // The case has 7 x 10 cells: not enough for ninety boxes of ammunition.
    let error = save.change(json!({ "add": [{ "id": 112_800_000, "category": "Ammo and crafting", "quantity": 1, "copies": 90 }] })).unwrap_err().to_string();
    assert!(error.contains("No room left"), "{error}");
}

#[test]
fn resident_evil_4_keeps_an_unknown_weapon_in_its_place() {
    let item = |id: i64| class(four::WEAPON, vec![("_ItemId", enumeration(id)), ("_CurrentAmmo", enumeration(0)), ("_CurrentDurability", signed(1000)), ("_CurrentItemCount", signed(1))]);
    let Data::Class(mut unknown) = item(278_213_056) else { unreachable!() };
    let shown = four::shown_item("case4:0".into(), &unknown, BAG, false);
    assert_eq!((shown["quantity"].clone(), shown["removable"].clone(), shown["movable"].clone()), (1000.into(), false.into(), false.into()));
    four::set_quantity(&mut unknown, ENDLESS);
    assert_eq!((unknown.int("_CurrentDurability"), unknown.int("_CurrentItemCount")), (ENDLESS, 1));
}

// ── Resident Evil 7 ──

fn seven() -> Opened {
    let of = |value: Data| list(vec![Class::new("app.SaveData.Line", vec![("Key", enumeration(0)), ("Value", value)])]);
    let counter = |name: &str| Class::new("app.SaveValiablesInt", vec![("NameHash", unsigned(seven::wide_hash(name) as u32)), ("intFlag", signed(9))]);
    Opened::new(&RE7, "data003Slot.bin", vec![class("app.SaveData", vec![
        ("SavePlayerID", enumeration(0)), ("PlayTime", signed(7000)), ("GameDifficulty", enumeration(1)),
        ("PlayerSaveDataDicList", class("app.Players", vec![("Table", of(class("app.PlayerStatus.PlayerSaveDataClass", vec![("Health", float(1000.0)), ("StimulantLevel", signed(0))])))])),
        ("InventorySaveDataDicList", class("app.Inventories", vec![("Table", of(class("app.InventorySaveData", vec![("Items", list(Vec::new())), ("EquipItemID", text("")), ("ItemBoxItems", list(Vec::new())), ("InventoryExtendLv", enumeration(0))])))])),
        ("GlobalValiablesIntSaveDataList", list(vec![counter("Achievement_CountOfOpenItemBox"), counter("Achievement_CountOfFiles")])),
    ])])
}

#[test]
fn resident_evil_7_gives_the_rewards_and_counts_for_the_trophies() {
    let save = seven();
    assert_eq!(field_of(&save.sheet(), "BoxOpened"), 9);
    save.press("god");
    save.press("trophies");
    assert_eq!((field_of(&save.sheet(), "BoxOpened"), field_of(&save.sheet(), "FilesRead")), (0.into(), 32.into()));
    save.press("rewards");
    assert_eq!(named(&save.sheet(), "Infinite Ammo").len(), 1);
    save.change(json!({ "add": [{ "id": "Shotgun_M37", "category": "Weapons", "copies": 2 }] })).unwrap();
    save.press("ammo");
    // A big weapon takes a slot and the one under it: the next one goes beside.
    let guns = named(&save.sheet(), "M37 Shotgun");
    save.change(json!({ "move": { guns[0]["ref"].text(): BAG, guns[1]["ref"].text(): BAG } })).unwrap();
    assert!(named(&save.sheet(), "M37 Shotgun").iter().all(|gun| gun["place"] == BAG && gun["quantity"] == ENDLESS));
}

// ── Village ──

fn village() -> Opened {
    let line = Class::new("app.Line", vec![("Key", unsigned(3_613_960_333)), ("Value", class("app.ContentTimer.Storage", vec![("Time", number(12, 8, 5_000_000f64.to_bits())), ("Time_pause", number(12, 8, 1_000_000f64.to_bits()))]))]);
    Opened::new(&VILLAGE, "data001Slot.bin", vec![class("app.SaveDataGameSlot", vec![("SaveList", Data::List(engine::List { kind: 0x11, size: 8, classes: true, hashes: None, items: vec![
        class("app.PlayerInfo_SaveSection", vec![("SaveHealth", float(1000.0)), ("SaveHealth1Custom", boolean(false))]),
        class("app.GameRecordManager.SaveData", vec![("PlayUnit", class("app.PlayerUnit", vec![("Difficulty", unsigned(1_948_795_948)), ("CountOfDead", signed(4)), ("UsedMoney", signed(90_000))]))]),
        class("app.ContentTimer.SaveDataClass", vec![("TimerData", class("app.Timers", vec![("Table", list(vec![line]))]))]),
        class("app.InventoryManager.SaveData", vec![("datas", list(Vec::new())), ("money", signed(50))]),
    ] }))])])
}

#[test]
fn village_adds_an_item_only_where_the_case_has_room() {
    let save = village();
    assert_eq!(field_of(&save.sheet(), "PlayTime"), 4000);
    let ammo = json!({ "id": 1_179_972_000, "category": "Ammo", "quantity": 20 });
    assert!(save.change(json!({ "add": [ammo] })).unwrap_err().to_string().contains("Extra Baggage"));
    // Keys and materials take no place; three bags make the case bigger.
    save.change(json!({ "add": [{ "id": 269_218_988, "category": "Key items", "quantity": 3 }, { "id": 1_166_469_749, "category": "Crafting", "quantity": 9 }] })).unwrap();
    save.change(json!({ "add": [ammo, { "id": 4_186_049_118_i64, "category": "Weapons", "quantity": 1 }] })).unwrap();
    save.press("ammo");
    save.press("upgrades");
    let rifle = named(&save.sheet(), "F2 Rifle").remove(0);
    assert_eq!((rifle["level"].clone(), rifle["quantity"].clone()), (5.into(), ENDLESS.into()));
    save.press("trophies");
    assert_eq!((field_of(&save.sheet(), "Spent"), field_of(&save.sheet(), "PlayTime")), (0.into(), 7200.into()));
}

// ── Requiem ──

fn requiem() -> Opened { Opened::new(&REQUIEM, "data010Slot.bin", requiem_roots()) }

fn requiem_roots() -> Vec<Data> {
    let board = |user: &str, kind: &str| Class::new("app.Inventory.SaveData", vec![("_UserName", text(user)), ("_BoardTypeName", text(kind)), ("_Moneys", signed(100)), ("_PanelItems", list(Vec::new())),
        ("_PanelAttachments", list(Vec::new())), ("_Equips", list(vec![Class::new("app.Inventory.EquipSaveData", vec![("_SlotName", text("Primary")), ("_ItemIndex", signed(-1)), ("_ItemIDName", text(""))])])), ("_Shortcuts", list(Vec::new()))]);
    let wrapped = |data: Data| class("app.SaveServiceManager.WrappedSavedataObject", vec![("_Data", data)]);
    let timer = |name: &str, seconds: i64| Class::new("app.GameClock.OperationTimerBackup", vec![("_TimerTypeName", text(name)), ("_TimeCount", number(10, 8, (seconds * SECOND) as u64))]);
    vec![
        wrapped(class("app.GameSaveSlotHeader", vec![("_SaveCount", unsigned(2)), ("_ControlCharacterKindIdHash", unsigned(1_993_674_400)), ("_DifficultyHash", unsigned(1_449_966_879))])),
        wrapped(class("app.GameDifficultyManager.GameSavedata", vec![("DifficultyIDNameHash", unsigned(1_449_966_879))])),
        wrapped(class("app.GameClock.SaveData", vec![("_Backups", list(vec![timer("GameElapsedTime", 9000), timer("GameSystemElapsedTime", 2000)]))])),
        wrapped(class("app.InventoryManager.SaveData", vec![("_InventoryData", list(vec![board("User00", "Hand"), board("User00", "ItemBox"), board("User01", "Hand")]))])),
    ]
}

#[test]
fn requiem_fills_the_item_box_and_keeps_the_indexes_right() {
    let save = requiem();
    assert_eq!((field_of(&save.sheet(), "PlayTime"), field_of(&save.sheet(), "Difficulty")), (7000.into(), 1.into()));
    save.change(json!({ "fields": { "Difficulty": 3, "PlayTime": 60, "Money": 7 }, "add": [{ "id": "it00_00_000", "category": "Healing", "quantity": 2 }, { "id": "it10_00_000", "category": "Weapons", "copies": 2 }] })).unwrap();
    let sheet = save.sheet();
    assert_eq!((field_of(&sheet, "Difficulty"), field_of(&sheet, "PlayTime"), field_of(&sheet, "Money")), (3.into(), 60.into(), 7.into()));
    // The game brings a magazine back to its size: the button does not go over it.
    save.change(json!({ "quantities": { "box1:1": 1 } })).unwrap();
    save.press("ammo");
    assert!(item_of(&save.sheet(), "box1:1")["quantity"].as_i64().is_some_and(|rounds| (2..100).contains(&rounds)));
    save.change(json!({ "remove": ["box1:0"] })).unwrap();
    let guns = named(&save.sheet(), "Matilda IMP");
    assert_eq!(guns.iter().map(|gun| gun["ref"].string()).collect::<Vec<_>>(), ["box1:0", "box1:1"]);
}

#[test]
fn requiem_stacks_come_apart_and_enemies_fall_at_the_first_hit() {
    let save = requiem();
    save.press("reserve");
    let rounds = named(&save.sheet(), "12.7x55mm Ammo");
    assert_eq!(rounds.iter().map(|stack| stack["quantity"].as_i64().unwrap()).collect::<Vec<_>>(), [99; 5]);
    assert!(save.change(json!({ "quantities": { rounds[0]["ref"].text(): 1_000 } })).is_err(), "the game loses a stack like this one");
    let bar = |life: i64, player: bool| {
        let mut parts = vec![Class::new("app.structure.CharacterHitPointData", vec![("_CurrentHP", signed(life)), ("_CurrentMaxHP", signed(life))])];
        if player { parts.push(Class::new("app.structure.PlayerAbilityStructureData", Vec::new())) }
        Class::new("character", vec![("_StructureDatas", list(parts))])
    };
    let mut roots = requiem_roots();
    roots.push(class("app.CharacterManager.SlotSaveObject", vec![("_CharacterSaves", list(vec![bar(580, false), bar(0, false), bar(1_000_000, false), bar(800, true)]))]));
    let save = Opened::new(&REQUIEM, "data011Slot.bin", roots);
    save.press("weak");
    let sheet = save.sheet();
    assert!(crate::js::list(&sheet["presets"]).iter().all(|preset| preset["id"] != "weak"));
    let label = crate::js::list(&sheet["panels"]).iter().find(|panel| panel["id"] == "fight").unwrap()["entries"][0]["label"].string();
    assert!(label.contains(" 1 enemies"), "{label}");
}

#[test]
fn requiem_cuts_what_is_carried_into_stacks_the_game_keeps() {
    let save = requiem();
    let add = |id: &str, count: i64, to: &str| save.change(json!({ "add": [{ "id": id, "category": "Ammo", "quantity": count, "to": to }] }));
    add("it40_00_000", 99, "bag").unwrap();
    let stacks = |name: &str, note: &str| named(&save.sheet(), name).iter().filter(|stack| stack["note"] == note).map(|stack| stack["quantity"].as_i64().unwrap()).collect::<Vec<_>>();
    assert_eq!(stacks("Handgun Ammo", "Grace"), [35, 35, 29]);
    // Eight slots: the last stack is filled first, then five more.
    add("it40_00_000", 1_000, "bag").unwrap();
    assert_eq!(stacks("Handgun Ammo", "Grace"), [35; 8]);
    assert!(add("it40_01_000", 1, "bag").is_err(), "the pockets are full");
    add("it40_03_000", 250, "case").unwrap();
    assert_eq!(stacks("Machine Gun Ammo", "Leon"), [100, 100, 50]);
}

#[test]
fn requiem_fits_parts_on_a_weapon() {
    let save = requiem();
    save.change(json!({ "add": [{ "id": "it10_00_006", "category": "Weapons", "to": "case" }, { "id": "it00_00_000", "category": "Healing", "quantity": 1, "to": "case" }] })).unwrap();
    let parts = || -> Vec<(String, String, i64)> {
        crate::js::list(&save.sheet()["workshop"][0]["sockets"]).iter().filter(|socket| socket["now"].is_object()).map(|socket| (socket["name"].string(), socket["now"]["code"].string(), socket["now"]["level"].as_i64().unwrap())).collect()
    };
    let gun = save.sheet()["workshop"][0]["ref"].string();
    let fit = |wanted: Value| save.change(json!({ "workshop": { gun.as_str(): wanted } }));
    fit(json!({ "SocketE": { "code": "it30_00_507", "level": 2 }, "SocketN": { "code": "it30_00_702", "level": 1 } })).unwrap();
    assert_eq!(parts(), [("Muzzle and barrel".into(), "it30_00_507".into(), 2), ("Charm".into(), "it30_00_702".into(), 1)]);
    // Another charm takes the place of the first one, and what comes after keeps its weapon.
    fit(json!({ "SocketN": { "code": "it30_00_705", "level": 1 }, "SocketE": { "code": "it30_00_507", "level": 3 } })).unwrap();
    save.change(json!({ "remove": [gun.replace(":0", ":1")] })).unwrap();
    assert_eq!(parts(), [("Muzzle and barrel".into(), "it30_00_507".into(), 3), ("Charm".into(), "it30_00_705".into(), 1)]);
    assert!(fit(json!({ "SocketE": { "code": "it30_00_506", "level": 1 } })).is_err(), "the barrel of another weapon");
    fit(json!({ "SocketE": null, "SocketN": null })).unwrap();
    assert!(parts().is_empty() && save.sheet()["inventory"].as_array().is_some_and(|items| items.len() == 1));
    save.press("workshop");
    assert_eq!(parts().iter().map(|(_, _, level)| *level).collect::<Vec<_>>(), [1, 3, 3, 3]);
}

#[test]
fn requiem_brings_the_counters_just_below_the_trophies() {
    let line = |code: &str, field: &str, value: u32| Class::new("line", vec![("BonusIDHash", unsigned(wide_hash(code) as u32)), (field, unsigned(value))]);
    let (pro, secret) = ("bo60_00_400", "bo60_00_260");
    let roots = vec![class("app.AchievementManager.SystemSavedata", vec![("ClearPoint", unsigned(0)), ("AchievementProgressData", list(vec![line(pro, "ProgressCount", 12)])),
        ("AchievementSystemData", list(vec![line(pro, "Completed", 0), line(secret, "Completed", 0)]))])];
    let save = Opened::new(&REQUIEM, "data00-1.bin", roots);
    let sheet = save.sheet();
    let labels: Vec<String> = crate::js::list(&sheet["panels"]).iter().flat_map(|panel| crate::js::list(&panel["entries"])).map(|entry| entry["label"].string()).collect();
    assert!(labels.iter().any(|label| label == "Seasoned Pro: defeat 300 enemies") && labels.iter().any(|label| label.starts_with("One of these")), "{labels:?}");
    save.press("almost");
    assert!(crate::js::list(&save.sheet()["presets"]).iter().all(|preset| preset["id"] != "almost"));
}

#[test]
fn the_names_of_the_slots_are_read() {
    let numbers = ["data003Slot.bin", "data000.bin", "data00-1.bin", "data00-82.bin", "DATA200SLOT.BIN", "userdata0001", "data.bin"].map(slot_number);
    assert_eq!(numbers, [Some(3), Some(0), Some(-1), Some(-82), Some(200), None, None]);
}

#[test]
fn the_system_file_ticks_the_records() {
    let save = Opened::new(&RE3, "data00-1.bin", vec![class("offline.gamemastering.RecordManager.SystemSaveData",
        vec![("TotalShopPoint", signed(5)), ("difficultyOpenState", enumeration(0)), ("IsClearedRecord", numbers(2, 1, &[0; 5])), ("RecordProgressNumber", numbers(7, 4, &[0; 5])), ("IsOpenedReward", numbers(2, 1, &[0; 3])), ("IsShopItemPossessionFlag", numbers(2, 1, &[0; 4]))])]);
    save.press("trophies");
    save.change(json!({ "fields": { "Points": 99_999, "Open": 2 }, "panels": { "records": { "1": 0 } } })).unwrap();
    let sheet = save.sheet();
    let ticked = |id: &str| crate::js::list(&sheet["panels"]).iter().find(|panel| panel["id"] == id).map(|panel| crate::js::list(&panel["entries"]).iter().filter(|entry| entry["value"] == 1).count());
    assert_eq!((ticked("records"), ticked("rewards"), ticked("shop")), (Some(3), Some(3), Some(4)));
    assert_eq!(field_of(&sheet, "Points"), 99_999);
}
