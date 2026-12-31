//! Devil May Cry 5 and its Special Edition (data000.bin on PS4 and PS5).
//!
//! GarlicTransfer Enhanced's own editor, on the RE Engine reader of the app. The
//! keys were found by Rival99900 in his own copy of the game: one for the PS4,
//! one for the PS5. The names of the values come from RE_RSZ by alphazolam
//! (MIT), and what "everything" means from a finished save.
use super::common::*;
use super::resident_evil::engine::{Cipher, Class, Data, Save, DMC5_KEYS};
use super::resident_evil::{data_files, slot_number};
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const GAME: &str = "app.GameData";
/// The missions and the secret missions of Vergil, in the Special Edition.
const VERGIL_MISSIONS: u32 = 0xaaee_37bf;
const VERGIL_SECRETS: u32 = 0x2dbe_df08;
const DIFFICULTIES: [&str; 7] = ["Human", "Devil Hunter", "Son of Sparda", "Dante Must Die", "Heaven or Hell", "Hell and Hell", "Legendary Dark Knight"];
const S_RANK: i64 = 1;
/// (name in the save, label, highest, what a finished save has)
const NUMBERS: [(&str, &str, &str, i64); 5] = [
    ("RedOrbCount", "Red Orbs", "Orbs", 99_999_999), ("BloodyPalaceRedOrbCount", "Red Orbs of the Bloody Palace", "Orbs", 99_999_999), ("GoldOrbCount", "Gold Orbs", "Orbs", 99),
    ("BlueOrbCompCount", "Blue Orbs (health)", "Health and Devil Trigger", 99), ("PurpleOrbCompCount", "Purple Orbs (Devil Trigger)", "Health and Devil Trigger", 99),
];
const RICH: i64 = 9_999_999;
/// Health and Devil Trigger of a finished save.
const FINISHED: [(&str, i64); 2] = [("BlueOrbCompCount", 8), ("PurpleOrbCompCount", 2)];
const SWORDS: [&str; 6] = ["Rebellion", "Sparda", "Devil Sword Dante", "Balrog", "King Cerberus", "Cavaliere"];
const GUNS: [&str; 6] = ["Ebony & Ivory", "Coyote-A", "Kalina Ann", "Kalina Ann 2", "Double Kalina Ann", "Dr. Faust"];
const ARMS: [(&str, &str, &[&str]); 2] = [("s", "DanteWeaponSUnlock", &SWORDS), ("l", "DanteWeaponLUnlock", &GUNS)];
/// The Devil Breakers of the game itself; the ones after them belong to its extra content.
const BREAKERS: usize = 8;
const PLENTY: i64 = 99;
/// The skills of a finished save, for each of the lists of the save.
const SKILLS: [[u64; 2]; 4] = [[0x1FFB_FFFF_FEB6, 0], [0x7F_006E_7FFE_FFBE, 0], [0xFFFF_FFFF_FFFF_FFBE, 3], [0x1FE9_FF3F_FEB6 | 0x05BB_DF7E_FDB6, 0]];
const SKILL_LISTS: [&str; 4] = ["unlockFlag", "referedFlag", "possessFlag", "equipFlag"];
const SECRETS: i64 = 4095;
const ENEMIES: i64 = 524_287;
const UNLOCKS: [(&str, &str); 5] = [
    ("menus", "Every page of the main menu, the Bloody Palace and The Void included"), ("secrets", "Every secret mission found and cleared"), ("costumes", "The two other outfits of the heroes you have"),
    ("gallery", "Every scene, enemy and boss of the gallery"), ("void", "Every enemy of The Void"),
];

fn open(data: &[u8]) -> Result<Save> {
    let mut last = Error::new("This is not a save of Devil May Cry 5.");
    for key in DMC5_KEYS {
        match Save::read(data, Cipher::Blowfish(key)).or_else(|_| Save::read_half(data, key)) {
            Ok(save) => return Ok(save),
            Err(error) => last = error,
        }
    }
    Err(last)
}

fn read(path: &Path) -> Result<(PathBuf, Save)> {
    let mut last = Error::new("No data000.bin here: choose the save SAVESERVICE-LINE-0-0 of the game. The slots with data001Slot.bin only hold pictures.");
    for file in data_files(path)?.into_iter().filter(|file| slot_number(&files::name_of(file)) == Some(0)) {
        match open(&files::read(&file)?) {
            Ok(save) if save.find(GAME).is_some() => return Ok((file, save)),
            Ok(_) => {}
            Err(error) => last = error,
        }
    }
    Err(last)
}

fn game(save: &Save) -> Result<&Class> { save.find(GAME).ok_or_else(|| Error::new("This is not a save of Devil May Cry 5.")) }

fn set_all(list: Option<&mut Vec<Data>>, value: i64) { list.into_iter().flatten().for_each(|one| one.set_int(value)) }

/// The missions of the heroes, then those of Vergil: (its place, a difficulty)
fn levels(game: &Class) -> Vec<(String, String, bool)> {
    let shown = |kind: &str, whose: &str, level: &Class| {
        let number = level.int("Level");
        let name = DIFFICULTIES.get(number as usize).copied().unwrap_or("Other");
        let done = level.int("IsAllCleared") != 0 && level.classes("ClearData").all(|mission| mission.int("IsCleared") != 0 && mission.int("Rank") <= S_RANK);
        (format!("{kind}{number}"), format!("{name}{whose}"), done)
    };
    let mut found: Vec<_> = game.classes("MissionClearData").map(|level| shown("m", "", level)).collect();
    if let Some(Data::List(list)) = game.at(VERGIL_MISSIONS) { found.extend(list.items.iter().filter_map(Data::class).map(|level| shown("v", " (Vergil)", level))) }
    found
}

fn clear(level: &mut Class) {
    for key in ["IsOpened", "IsAllCleared"] { level.set(key, 1) }
    for mission in level.classes_mut("ClearData") {
        mission.set("IsCleared", 1);
        if mission.int("Rank") > S_RANK { mission.set("Rank", S_RANK) }
    }
}

/// Both words of the skills of a list.
fn has_skills(list: &Class, wanted: [u64; 2]) -> bool {
    list.list("possessFlag").iter().zip(wanted).all(|(word, wanted)| word.int() as u64 & wanted == wanted)
}

fn unlocked(game: &Class, key: &str) -> Option<bool> {
    let every = |class: &Class, list: &str, value: i64| !class.list(list).is_empty() && class.list(list).iter().all(|one| one.int() == value);
    Some(match key {
        "menus" => every(game, "MainMenuInfo", 1),
        "secrets" => game.class("SecretMissionClearData")?.int("ClearFlag") & SECRETS == SECRETS,
        "costumes" => game.classes("PlProperty").filter(|hero| is_open(hero)).all(|hero| hero.int("CostumeOwnFlag") & 7 == 7),
        "gallery" => every(game.class("GallerySaveData")?, "CutSceneListData", 1),
        _ => game.int("VoidEnemyRegister") & ENEMIES == ENEMIES,
    })
}

fn is_open(hero: &Class) -> bool { hero.class("OpenFlag").is_some_and(|flag| flag.int("isOpen") != 0) }

fn unlock(game: &mut Class, key: &str) -> Result<()> {
    match key {
        "menus" => set_all(game.list_mut("MainMenuInfo"), 1),
        "secrets" => {
            let clear = |secrets: &mut Class| for name in ["EnterFlag", "ReferFlag", "ClearFlag"] { secrets.set(name, secrets.int(name) | SECRETS) };
            if let Some(secrets) = game.class_mut("SecretMissionClearData") { clear(secrets) }
            if let Some(secrets) = game.at_mut(VERGIL_SECRETS).and_then(Data::class_mut) { clear(secrets) }
        }
        "costumes" => for hero in game.classes_mut("PlProperty").filter(|hero| is_open(hero)) { hero.set("CostumeOwnFlag", hero.int("CostumeOwnFlag") | 7) },
        "gallery" => if let Some(gallery) = game.class_mut("GallerySaveData") {
            set_all(gallery.list_mut("CutSceneListData"), 1);
            set_all(gallery.list_mut("GalleryEnemyPhoto"), 1);
            for photo in gallery.list_mut("BossPhotoReleaseData").into_iter().flatten().filter(|photo| photo.int() == 0) { photo.set_int(1) }
        },
        "void" => game.set("VoidEnemyRegister", game.int("VoidEnemyRegister") | ENEMIES),
        _ => bail!("Unknown value {key}."),
    }
    Ok(())
}

pub fn inspect(path: &Path) -> Result {
    let (file, save) = read(path)?;
    let game = game(&save)?;
    let name = files::name_of(&file);
    let special = game.at(VERGIL_MISSIONS).is_some();
    let mut sheet = Sheet { id: name.clone(), file: name, name: "Devil Hunter".into(), place: if special { "Special Edition" } else { "One save" }.into(), panels_name: "Arsenal and unlocks", ..Sheet::default() };
    for (key, label, group, high) in NUMBERS {
        if game.get(key).is_some() { sheet.fields.push(labeled(field(key, game.int(key), group, 0, high.max(game.int(key))), label)) }
    }
    let arms: Vec<Value> = ARMS.iter().flat_map(|(kind, list, names)| game.list(list).iter().zip(names.iter()).enumerate().map(move |(at, (one, name))| toggle(format!("{kind}{at}"), name, one.int() != 0))).collect();
    if !arms.is_empty() { sheet.panels.push(panel("arms", "Dante's weapons", arms, "In the order of the game: the last sword and gun come from the end of the story.")) }
    let open: Vec<bool> = game.classes("GauntletInfo").map(|flag| flag.int("isOpen") != 0).collect();
    let breakers: Vec<Value> = game.list("PossessGauntletNum").iter().enumerate().filter(|(at, count)| *at < BREAKERS || count.int() > 0 || open.get(*at) == Some(&true))
        .map(|(at, count)| entry(at, &format!("Devil Breaker {}{}", at + 1, if at < BREAKERS { "" } else { " (extra content)" }), count.int(), 0, PLENTY.max(count.int()))).collect();
    if !breakers.is_empty() { sheet.panels.push(panel("breakers", "Nero's Devil Breakers", breakers, "How many you have, in the order of the shop. A new one is unlocked in the shop too.")) }
    let lists: Vec<&Class> = game.classes("SkillMemory").collect();
    if !lists.is_empty() {
        let done = lists.iter().zip(SKILLS).all(|(list, wanted)| has_skills(list, wanted));
        sheet.panels.push(panel("skills", "Skills", vec![toggle("all", "Every skill of the heroes, bought and equipped", done)], "The ones of a finished save, at their highest level."));
    }
    let missions = levels(game).into_iter().map(|(key, label, done)| toggle(key, &format!("{label}: every mission cleared with an S rank"), done)).collect();
    sheet.panels.push(panel("missions", "Missions", missions, "It also opens the difficulty. Your scores stay as they are."));
    sheet.panels.push(panel("unlocks", "Unlocks", UNLOCKS.iter().filter_map(|(key, label)| Some(toggle(key, label, unlocked(game, key)?))).collect(), ""));
    let rich = sheet.below(&[("RedOrbCount", RICH), ("BloodyPalaceRedOrbCount", RICH), ("GoldOrbCount", PLENTY)]);
    sheet.button("money", "Orbs", "gem", "9,999,999 Red Orbs for the story and for the Bloody Palace, 99 Gold Orbs to stand up again.", json!({ "fields": rich }));
    let bars = sheet.below(&FINISHED);
    sheet.button("bars", "Full health and Devil Trigger bars", "heart", "As long as a finished save has them.", json!({ "fields": bars }));
    let god = sheet.below(&[("BlueOrbCompCount", PLENTY), ("PurpleOrbCompCount", PLENTY)]);
    sheet.button("god", "God mode", "shield", "99 Blue Orbs and 99 Purple Orbs, for bars the game never gives. Not tried in the game yet: go back to 8 and 2 if a bar looks wrong.", json!({ "fields": god }));
    let arms = sheet.unticked(&["arms", "skills"]);
    sheet.button("arms", "Every weapon and skill", "sword", "The weapons of Dante and the skills of everyone.", json!({ "panels": arms }));
    let few: Map<String, Value> = sheet.panels.iter().filter(|panel| panel["id"] == "breakers").flat_map(|panel| crate::js::list(&panel["entries"])).filter(|line| line["value"].as_i64() < Some(PLENTY)).map(|line| (line["key"].string(), PLENTY.into())).collect();
    sheet.button("breakers", "99 of each Devil Breaker", "hammer", "Break as many as you like.", if few.is_empty() { json!({}) } else { json!({ "panels": { "breakers": few } }) });
    let unlocks = sheet.unticked(&["unlocks"]);
    sheet.button("unlocks", "Every unlock", "key", "The pages of the menu, the secret missions, the outfits, the gallery and The Void.", json!({ "panels": unlocks }));
    let missions = sheet.unticked(&["missions"]);
    sheet.button("trophies", "Trophies: every mission with an S rank", "trophy", "Every difficulty is open and finished. Finish one mission after it for the trophies to come.", json!({ "panels": missions }));
    let at = game.int("StoryMissionNo");
    if at > 0 { sheet.about.push(json!(["Mission", at])) }
    if let Some(name) = DIFFICULTIES.get(game.int("StoryDifficulty") as usize) { sheet.about.push(json!(["Difficulty", name])) }
    sheet.warnings.push("Play offline with an edited save: the Bloody Palace has a ranking.".into());
    Ok(json!({ "editor": "devil-may-cry-5", "characters": [sheet.json()] }))
}

pub fn catalog() -> Value { json!({}) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut save) = read(path)?;
    let mut done = Vec::new();
    let game = save.find_mut(GAME).ok_or_else(|| Error::new("This is not a save of Devil May Cry 5."))?;
    for (key, value) in each(changes, "fields") {
        let Some((_, label, _, high)) = NUMBERS.iter().find(|number| number.0 == key) else { bail!("Unknown value {key}.") };
        let value = clamp(value, 0, (*high).max(game.int(key)), label)?;
        game.set(key, value);
        done.push(format!("{label} = {value}"));
    }
    let panels = changes.key("panels");
    let mut arms = Vec::new();
    for (key, value) in each(panels, "arms") {
        let found = ARMS.iter().find_map(|(kind, list, names)| Some((*list, key.strip_prefix(kind)?.parse::<usize>().ok()?, *names))).filter(|(_, at, names)| *at < names.len());
        let Some((list, at, names)) = found else { bail!("Unknown weapon {key}.") };
        if let Some(one) = game.list_mut(list).and_then(|list| list.get_mut(at)) { one.set_int(on(value).into()) }
        arms.push(format!("{}: {}", names[at], yes(on(value))));
    }
    counted(&mut done, "Weapons", arms);
    let mut breakers = Vec::new();
    for (key, value) in each(panels, "breakers") {
        let value = clamp(value, 0, 9_999, "Devil Breaker")?;
        let at = key.parse::<usize>().ok().filter(|at| *at < game.list("PossessGauntletNum").len()).ok_or_else(|| Error::new(format!("Unknown Devil Breaker {key}.")))?;
        if let Some(one) = game.list_mut("PossessGauntletNum").and_then(|list| list.get_mut(at)) { one.set_int(value) }
        if value > 0 && at < BREAKERS { if let Some(flag) = game.classes_mut("GauntletInfo").nth(at) { flag.set("isOpen", 1) } }
        breakers.push(format!("Devil Breaker {} x{value}", at + 1));
    }
    counted(&mut done, "Devil Breakers", breakers);
    if each(panels, "skills").any(|(_, value)| on(value)) {
        for (list, wanted) in game.classes_mut("SkillMemory").zip(SKILLS) {
            for name in SKILL_LISTS {
                for (word, wanted) in list.list_mut(name).into_iter().flatten().zip(wanted) {
                    if let Data::Number(_, 8, word) = word { *word |= wanted }
                }
            }
        }
        done.push("Every skill bought".into());
    }
    let known = levels(game);
    let mut missions = Vec::new();
    for (key, _) in each(panels, "missions").filter(|(_, value)| on(value)) {
        let Some((_, label, _)) = known.iter().find(|level| level.0 == key) else { bail!("Unknown difficulty {key}.") };
        let number = key[1..].parse::<i64>().unwrap_or(-1);
        if key.starts_with('m') { game.classes_mut("MissionClearData").filter(|level| level.int("Level") == number).for_each(clear) }
        else if let Some(Data::List(list)) = game.at_mut(VERGIL_MISSIONS) { list.items.iter_mut().filter_map(Data::class_mut).filter(|level| level.int("Level") == number).for_each(clear) }
        missions.push(format!("{label}: every mission with an S rank"));
    }
    counted(&mut done, "Difficulties finished", missions);
    for (key, _) in each(panels, "unlocks").filter(|(_, value)| on(value)) {
        unlock(game, key)?;
        done.push(UNLOCKS.iter().find(|one| one.0 == key).map_or("Unlocked", |one| one.1).into());
    }
    let data = save.write()?;
    let written = keep(&file, &data, |data| if open(data)?.roots == save.roots { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::super::resident_evil::engine::{boolean, list as classes, name, signed, unsigned, Field, List};
    use super::*;

    fn made(key: &'static [u8]) -> Save {
        let some = |kind: i32, size: u32, count: usize| Data::List(List { kind, size, classes: false, hashes: None, items: vec![Data::Number(kind, size, 0); count] });
        let flag = || Class::new("app.menu.OpenFlag", vec![("isOpen", boolean(false))]);
        let mission = || Class::new("app.LevelClearData.Mission", vec![("IsCleared", boolean(false)), ("Rank", signed(5))]);
        let level = |number: i64| Class::new("app.LevelClearData", vec![("Level", signed(number)), ("IsOpened", boolean(false)), ("IsAllCleared", boolean(false)), ("ClearData", classes(vec![mission(), mission()]))]);
        let skills = || Class::new("app.menu.SkillMemory", SKILL_LISTS.map(|list| (list, some(10, 8, 2))).into());
        let hero = Class::new("app.PlayerProperty", vec![("OpenFlag", Data::Class(Class::new("app.menu.OpenFlag", vec![("isOpen", boolean(true))]))), ("CostumeOwnFlag", unsigned(1))]);
        let secrets = Class::new("app.SecretClearData", vec![("EnterFlag", unsigned(0)), ("ReferFlag", unsigned(0)), ("ClearFlag", unsigned(1))]);
        let gallery = Class::new("gallery", vec![("CutSceneListData", some(4, 1, 3)), ("GalleryEnemyPhoto", some(2, 1, 2)), ("BossPhotoReleaseData", some(7, 4, 2))]);
        let mut fields: Vec<(&str, Data)> = NUMBERS.map(|number| (number.0, signed(3))).into();
        fields.extend([("StoryDifficulty", signed(1)), ("StoryMissionNo", signed(2)), ("MissionClearData", classes(vec![level(0), level(3)])), ("SecretMissionClearData", Data::Class(secrets)), ("VoidEnemyRegister", signed(1)), ("MainMenuInfo", some(2, 1, 9)),
            ("PlProperty", classes(vec![hero])), ("GauntletInfo", classes((0..16).map(|_| flag()).collect())), ("PossessGauntletNum", some(7, 4, 16)), ("DanteWeaponSUnlock", some(2, 1, 16)), ("DanteWeaponLUnlock", some(2, 1, 16)),
            ("SkillMemory", classes((0..4).map(|_| skills()).collect())), ("GallerySaveData", Data::Class(gallery))]);
        Save::new(Cipher::Blowfish(key), vec![Field { name: name("game"), data: Data::Class(Class::new(GAME, fields)) }])
    }

    #[test]
    fn both_consoles_are_read_and_everything_is_unlocked() {
        for key in DMC5_KEYS {
            let folder = tests_folder("devil-may-cry-5");
            std::fs::write(folder.join("data000.bin"), made(key).write().unwrap()).unwrap();
            let sheet = || inspect(&folder).unwrap()["characters"][0].clone();
            let presets = crate::js::list(&sheet()["presets"]).to_vec();
            assert_eq!(presets.iter().map(|preset| preset["id"].string()).collect::<Vec<_>>(), ["money", "bars", "god", "arms", "breakers", "unlocks", "trophies"]);
            for preset in presets { apply(&folder, &preset["changes"]).unwrap(); }
            let after = sheet();
            assert_eq!(after["presets"], json!([]), "nothing is left to do");
            assert_eq!(after["fields"][0]["value"], RICH);
            assert!(apply(&folder, &json!({ "fields": { "GoldOrbCount": 1_000 } })).is_err());
            assert!(apply(&folder, &json!({ "panels": { "arms": { "s9": 1 } } })).is_err());
        }
    }

    /// A tool of the community leaves the mark encrypted and the rest in clear.
    #[test]
    fn a_file_that_was_half_decrypted_goes_back_to_the_game() {
        let folder = tests_folder("devil-may-cry-5-half");
        let mut plain = made(DMC5_KEYS[0]);
        let game = plain.write().unwrap();
        plain.leave_open();
        let mut half = plain.write().unwrap();
        half[16..24].copy_from_slice(&game[16..24]);
        std::fs::write(folder.join("data000.bin"), &half).unwrap();
        apply(&folder, &json!({ "fields": { "RedOrbCount": 3 } })).unwrap();
        assert_eq!(files::read(folder.join("data000.bin")).unwrap(), game);
    }

    /// A folder with several saves lists them, the wrong file finds the right one beside it.
    #[test]
    fn the_player_chooses_among_the_saves_of_a_folder() {
        let folder = tests_folder("devil-may-cry-5-choices");
        for name in ["one", "two", "pictures"] { std::fs::create_dir_all(folder.join(name)).unwrap(); }
        for name in ["one", "two"] { std::fs::write(folder.join(name).join("data000.bin"), made(DMC5_KEYS[1]).write().unwrap()).unwrap(); }
        std::fs::write(folder.join("pictures/data001Slot.bin"), "pictures").unwrap();
        std::fs::write(folder.join("one/manifest.json"), "{}").unwrap();
        let choices = |chosen: &[&str]| super::super::choices("devil-may-cry-5", &chosen.iter().map(|one| folder.join(one)).collect::<Vec<_>>());
        let lines = choices(&[""]);
        assert_eq!(lines.iter().map(|line| line["error"].is_null()).collect::<Vec<_>>(), [true, true, false]);
        assert_eq!((lines[0]["file"].text(), lines[0]["names"][0].text()), ("data000.bin", "Devil Hunter · One save"));
        let beside = choices(&["one/manifest.json"]);
        assert_eq!((beside.len(), beside[0]["target"].string()), (1, files::text(folder.join("one"))));
        assert_eq!(choices(&["one/data000.bin", "two/data000.bin"]).len(), 2);
    }
}
