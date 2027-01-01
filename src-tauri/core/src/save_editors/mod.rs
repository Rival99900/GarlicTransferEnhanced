//! The Save Editor page: one module for each game, a backup before each edit
//! (<data>/save-editor/backups/<editor>/<time>/), and a log of its own
//! (<data>/logs/save-editor.log) that the bug report can include.
//!
//! The editors read decrypted PS4/PS5 saves only (the files GarlicSaves or a
//! jailbroken PS5 writes in a decrypted workspace), and never use the network.
mod ac_chronicles;
mod aliens_fireteam;
mod anvil;
mod bloodborne;
mod captain_tsubasa;
mod clair_obscur;
mod common;
mod des;
mod devil_may_cry;
mod crimson_desert;
mod detroit;
mod devil_may_cry_4;
mod devil_may_cry_5;
mod devil_may_cry_definitive;
mod ds1;
mod ds2;
mod ds3;
mod dragon_quest_3;
mod star_wars_galactic_racer;
mod dying_light;
mod dynasty_warriors;
mod er;
mod fighterz;
mod forza;
mod god_of_war;
mod gta5;
pub(crate) mod gta6;
mod gta_trilogy;
mod gvas;
mod hogwarts;
mod kakarot;
mod kingdom_come;
mod kingdom_hearts_3;
mod lop;
mod midnight_suns;
mod monster_hunter_rise;
mod need_for_speed;
mod nr;
mod onimusha_2;
mod palworld;
mod pbzs;
mod phantom_blade;
mod pixeljunk;
mod presets;
mod proto;
mod resident_evil;
mod resident_evil_classics;
mod sekiro;
mod rise_of_the_ronin;
mod satisfactory;
mod seven_days;
mod seven_days_ps5;
mod silent_hill;
mod simple;
mod solo_leveling;
mod sparking_zero;
mod spider_man;
mod witcher;
mod sucker_punch;
mod wuchang;
mod wukong;
mod xenoverse;

use crate::app::{path_of, unknown, App};
use crate::error::{Error, Result};
use crate::host::Pick;
use crate::js::{cut, list, merge, Js};
use crate::{bail, files};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use serde_json::{json, Map, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const LOG_LIMIT: u64 = 512 * 1024;
const FIND_DEPTH: usize = 4;
/// How many saves of a folder are looked at to let the player choose.
const MOST_CHOICES: usize = 40;
/// Pictures of the items the player adds: how many, and how big before they are converted.
const MOST_PICTURES: usize = 4000;
const BIGGEST_PICTURE: u64 = 24 * 1024 * 1024;

struct Editor { id: &'static str, inspect: fn(&Path) -> Result, apply: fn(&Path, &Value) -> Result, catalog: fn() -> Value }

macro_rules! resident_evil {
    ($game:ident) => {
        Editor { id: resident_evil::$game.id, inspect: |target| resident_evil::inspect(&resident_evil::$game, target), apply: |target, changes| resident_evil::apply(&resident_evil::$game, target, changes), catalog: resident_evil::$game.catalog }
    };
}

macro_rules! assassins_creed {
    ($at:literal) => {
        Editor { id: anvil::GAMES[$at].id, inspect: |target| anvil::inspect(&anvil::GAMES[$at], target), apply: |target, changes| anvil::apply(&anvil::GAMES[$at], target, changes), catalog: || anvil::catalog(&anvil::GAMES[$at]) }
    };
}

static EDITORS: [Editor; 103] = [
    Editor { id: "gta-6", inspect: gta6::inspect, apply: gta6::apply, catalog: gta6::catalog },
    Editor { id: "gta-5", inspect: gta5::inspect, apply: gta5::apply, catalog: gta5::catalog },
    Editor { id: "gta-3", inspect: gta_trilogy::three::inspect, apply: gta_trilogy::apply, catalog: gta_trilogy::three::catalog },
    Editor { id: "gta-vice-city", inspect: gta_trilogy::vice::inspect, apply: gta_trilogy::apply, catalog: gta_trilogy::vice::catalog },
    Editor { id: "gta-san-andreas", inspect: gta_trilogy::andreas::inspect, apply: gta_trilogy::apply, catalog: gta_trilogy::andreas::catalog },
    Editor { id: "nfs-rivals", inspect: need_for_speed::rivals::inspect, apply: need_for_speed::rivals::apply, catalog: need_for_speed::catalog },
    Editor { id: "nfs-hot-pursuit", inspect: need_for_speed::hot_pursuit::inspect, apply: need_for_speed::hot_pursuit::apply, catalog: need_for_speed::catalog },
    Editor { id: "nfs-payback", inspect: need_for_speed::locked, apply: need_for_speed::never, catalog: need_for_speed::catalog },
    Editor { id: "nfs-heat", inspect: need_for_speed::locked, apply: need_for_speed::never, catalog: need_for_speed::catalog },
    Editor { id: "nfs-unbound", inspect: need_for_speed::locked, apply: need_for_speed::never, catalog: need_for_speed::catalog },
    Editor { id: "bloodborne", inspect: bloodborne::inspect, apply: bloodborne::apply, catalog: bloodborne::catalog },
    Editor { id: "devil-may-cry-1", inspect: devil_may_cry::first::inspect, apply: devil_may_cry::first::apply, catalog: devil_may_cry::first::catalog },
    Editor { id: "devil-may-cry-2", inspect: devil_may_cry::second::inspect, apply: devil_may_cry::second::apply, catalog: devil_may_cry::second::catalog },
    Editor { id: "devil-may-cry-3", inspect: devil_may_cry::third::inspect, apply: devil_may_cry::third::apply, catalog: devil_may_cry::third::catalog },
    Editor { id: "devil-may-cry-4", inspect: devil_may_cry_4::inspect, apply: devil_may_cry_4::apply, catalog: devil_may_cry_4::catalog },
    Editor { id: "devil-may-cry-5", inspect: devil_may_cry_5::inspect, apply: devil_may_cry_5::apply, catalog: devil_may_cry_5::catalog },
    Editor { id: "dmc-definitive-edition", inspect: devil_may_cry_definitive::inspect, apply: devil_may_cry_definitive::apply, catalog: devil_may_cry_definitive::catalog },
    Editor { id: "monster-hunter-rise", inspect: monster_hunter_rise::inspect, apply: monster_hunter_rise::apply, catalog: monster_hunter_rise::catalog },
    Editor { id: "xenoverse", inspect: xenoverse::one::inspect, apply: xenoverse::one::apply, catalog: xenoverse::one::catalog },
    Editor { id: "xenoverse-2", inspect: xenoverse::two::inspect, apply: xenoverse::two::apply, catalog: xenoverse::two::catalog },
    Editor { id: "dragon-ball-fighterz", inspect: fighterz::inspect, apply: fighterz::apply, catalog: fighterz::catalog },
    Editor { id: "dragon-ball-kakarot", inspect: kakarot::inspect, apply: kakarot::apply, catalog: kakarot::catalog },
    Editor { id: "dragon-ball-sparking-zero", inspect: sparking_zero::inspect, apply: sparking_zero::apply, catalog: sparking_zero::catalog },
    Editor { id: "pixeljunk-monsters-2", inspect: pixeljunk::inspect, apply: pixeljunk::apply, catalog: pixeljunk::catalog },
    Editor { id: "kingdom-come-deliverance", inspect: kingdom_come::one::inspect, apply: kingdom_come::one::apply, catalog: kingdom_come::one::catalog },
    Editor { id: "kingdom-come-deliverance-2", inspect: kingdom_come::two::inspect, apply: kingdom_come::two::apply, catalog: kingdom_come::two::catalog },
    Editor { id: "kingdom-hearts-3", inspect: kingdom_hearts_3::inspect, apply: kingdom_hearts_3::apply, catalog: kingdom_hearts_3::catalog },
    Editor { id: "palworld", inspect: palworld::inspect, apply: palworld::apply, catalog: palworld::catalog },
    Editor { id: "spider-man", inspect: spider_man::one::inspect, apply: spider_man::one::apply, catalog: spider_man::catalog },
    Editor { id: "spider-man-miles-morales", inspect: spider_man::miles::inspect, apply: spider_man::miles::apply, catalog: spider_man::catalog },
    Editor { id: "spider-man-2", inspect: spider_man::two::inspect, apply: spider_man::two::apply, catalog: spider_man::catalog },
    Editor { id: "captain-tsubasa-2", inspect: captain_tsubasa::inspect, apply: captain_tsubasa::apply, catalog: captain_tsubasa::catalog },
    Editor { id: "clair-obscur", inspect: clair_obscur::inspect, apply: clair_obscur::apply, catalog: clair_obscur::catalog },
    Editor { id: "dying-light", inspect: dying_light::one::inspect, apply: dying_light::one::apply, catalog: dying_light::one::catalog },
    Editor { id: "dying-light-enhanced", inspect: dying_light::one::inspect, apply: dying_light::one::apply, catalog: dying_light::one::catalog },
    Editor { id: "dying-light-2", inspect: dying_light::two::two::inspect, apply: dying_light::two::two::apply, catalog: dying_light::two::two::catalog },
    Editor { id: "dying-light-the-beast", inspect: dying_light::two::beast::inspect, apply: dying_light::two::beast::apply, catalog: dying_light::two::beast::catalog },
    Editor { id: "midnight-suns", inspect: midnight_suns::inspect, apply: midnight_suns::apply, catalog: midnight_suns::catalog },
    Editor { id: "satisfactory", inspect: satisfactory::inspect, apply: satisfactory::apply, catalog: satisfactory::catalog },
    Editor { id: "ghost-of-tsushima", inspect: sucker_punch::tsushima::inspect, apply: sucker_punch::tsushima::apply, catalog: sucker_punch::catalog },
    Editor { id: "ghost-of-yotei", inspect: sucker_punch::yotei::inspect, apply: sucker_punch::yotei::apply, catalog: sucker_punch::catalog },
    Editor { id: "silent-hill-2", inspect: silent_hill::two::inspect, apply: silent_hill::two::apply, catalog: silent_hill::two::catalog },
    Editor { id: "silent-hill-f", inspect: silent_hill::f::inspect, apply: silent_hill::f::apply, catalog: silent_hill::f::catalog },
    Editor { id: "forza-horizon-5", inspect: forza::inspect, apply: forza::apply, catalog: forza::catalog },
    Editor { id: "crimson-desert", inspect: crimson_desert::inspect, apply: crimson_desert::apply, catalog: crimson_desert::catalog },
    Editor { id: "detroit-become-human", inspect: detroit::inspect, apply: detroit::apply, catalog: detroit::catalog },
    Editor { id: "aliens-fireteam-elite", inspect: aliens_fireteam::one::inspect, apply: aliens_fireteam::one::apply, catalog: aliens_fireteam::one::catalog },
    Editor { id: "aliens-fireteam-elite-2", inspect: aliens_fireteam::two::inspect, apply: aliens_fireteam::two::apply, catalog: aliens_fireteam::two::catalog },
    Editor { id: "star-wars-galactic-racer", inspect: star_wars_galactic_racer::inspect, apply: star_wars_galactic_racer::apply, catalog: star_wars_galactic_racer::catalog },
    Editor { id: "rise-of-the-ronin", inspect: rise_of_the_ronin::inspect, apply: rise_of_the_ronin::apply, catalog: rise_of_the_ronin::catalog },
    Editor { id: "dragon-quest-3", inspect: dragon_quest_3::inspect, apply: dragon_quest_3::apply, catalog: dragon_quest_3::catalog },
    Editor { id: "dynasty-warriors-9-empires", inspect: dynasty_warriors::inspect, apply: dynasty_warriors::apply, catalog: dynasty_warriors::catalog },
    Editor { id: "solo-leveling-arise-overdrive", inspect: solo_leveling::inspect, apply: solo_leveling::apply, catalog: solo_leveling::catalog },
    Editor { id: "onimusha-2", inspect: onimusha_2::inspect, apply: onimusha_2::apply, catalog: onimusha_2::catalog },
    Editor { id: "demons-souls", inspect: des::inspect, apply: des::apply, catalog: des::catalog },
    Editor { id: "dark-souls-1", inspect: ds1::inspect, apply: ds1::apply, catalog: ds1::catalog },
    Editor { id: "dark-souls-2", inspect: ds2::inspect, apply: ds2::apply, catalog: ds2::catalog },
    Editor { id: "dark-souls-3", inspect: ds3::inspect, apply: ds3::apply, catalog: ds3::catalog },
    Editor { id: "sekiro", inspect: sekiro::inspect, apply: sekiro::apply, catalog: sekiro::catalog },
    Editor { id: "witcher-3", inspect: witcher::inspect, apply: witcher::apply, catalog: witcher::catalog },
    Editor { id: "elden-ring", inspect: er::inspect, apply: er::apply, catalog: er::catalog },
    Editor { id: "nightreign", inspect: nr::inspect, apply: nr::apply, catalog: nr::catalog },
    Editor { id: "lies-of-p", inspect: lop::inspect, apply: lop::apply, catalog: lop::catalog },
    Editor { id: "black-myth-wukong", inspect: wukong::inspect, apply: wukong::apply, catalog: wukong::catalog },
    Editor { id: "phantom-blade-zero", inspect: phantom_blade::inspect, apply: phantom_blade::apply, catalog: phantom_blade::catalog },
    Editor { id: "seven-days-to-die", inspect: seven_days::inspect, apply: seven_days::apply, catalog: seven_days::catalog },
    Editor { id: "seven-days-to-die-ps5", inspect: seven_days_ps5::inspect, apply: seven_days_ps5::apply, catalog: seven_days_ps5::catalog },
    Editor { id: "hogwarts-legacy", inspect: hogwarts::inspect, apply: hogwarts::apply, catalog: hogwarts::catalog },
    Editor { id: "wuchang", inspect: wuchang::inspect, apply: wuchang::apply, catalog: wuchang::catalog },
    Editor { id: "god-of-war-2018", inspect: god_of_war::norse::inspect, apply: god_of_war::norse::apply, catalog: god_of_war::norse::catalog },
    Editor { id: "god-of-war-ragnarok", inspect: god_of_war::ragnarok::inspect, apply: god_of_war::ragnarok::apply, catalog: god_of_war::ragnarok::catalog },
    Editor { id: "god-of-war-3", inspect: god_of_war::third::inspect, apply: god_of_war::third::apply, catalog: god_of_war::third::catalog },
    Editor { id: "resident-evil-0", inspect: resident_evil_classics::zero::inspect, apply: resident_evil_classics::zero::apply, catalog: resident_evil_classics::zero::catalog },
    Editor { id: "resident-evil-hd", inspect: resident_evil_classics::hd::inspect, apply: resident_evil_classics::hd::apply, catalog: resident_evil_classics::hd::catalog },
    Editor { id: "resident-evil-code-veronica", inspect: resident_evil_classics::veronica::inspect, apply: resident_evil_classics::veronica::apply, catalog: resident_evil_classics::veronica::catalog },
    Editor { id: "resident-evil-4-2005", inspect: resident_evil_classics::four::inspect, apply: resident_evil_classics::four::apply, catalog: resident_evil_classics::four::catalog },
    Editor { id: "resident-evil-5", inspect: resident_evil_classics::five::inspect, apply: resident_evil_classics::five::apply, catalog: resident_evil_classics::five::catalog },
    Editor { id: "resident-evil-6", inspect: resident_evil_classics::six::inspect, apply: resident_evil_classics::six::apply, catalog: resident_evil_classics::six::catalog },
    resident_evil!(RE2),
    resident_evil!(RE3),
    resident_evil!(RE4),
    resident_evil!(RE7),
    resident_evil!(VILLAGE),
    resident_evil!(REQUIEM),
    assassins_creed!(0),
    assassins_creed!(1),
    assassins_creed!(2),
    assassins_creed!(3),
    assassins_creed!(4),
    assassins_creed!(5),
    assassins_creed!(6),
    assassins_creed!(7),
    assassins_creed!(8),
    assassins_creed!(9),
    assassins_creed!(10),
    assassins_creed!(11),
    assassins_creed!(12),
    assassins_creed!(13),
    assassins_creed!(14),
    assassins_creed!(15),
    Editor { id: "assassins-creed-chronicles-china", inspect: ac_chronicles::china::inspect, apply: ac_chronicles::china::apply, catalog: ac_chronicles::catalog },
    Editor { id: "assassins-creed-chronicles-india", inspect: ac_chronicles::india::inspect, apply: ac_chronicles::india::apply, catalog: ac_chronicles::catalog },
    Editor { id: "assassins-creed-chronicles-russia", inspect: ac_chronicles::russia::inspect, apply: ac_chronicles::russia::apply, catalog: ac_chronicles::catalog },
];

fn editor(id: &str) -> Result<&'static Editor> {
    EDITORS.iter().find(|editor| editor.id == id).ok_or_else(|| Error::new("Unknown save editor."))
}

/// The games and their editors, as the page shows them.
pub fn editors() -> &'static Value {
    static LIST: OnceLock<Value> = OnceLock::new();
    LIST.get_or_init(|| serde_json::from_str(crate::data::text("save-editors/editors.json")).expect("the list of the editors is valid"))
}

pub fn inspect(id: &str, target: &Path) -> Result {
    let editor = editor(id)?;
    let mut read = presets::with_presets(id, (editor.inspect)(target)?, editor.catalog);
    // The games whose bag keeps two stacks of the same thing apart: several can be added at once.
    if id.starts_with("resident-evil") || id.starts_with("seven-days") || ["palworld", "satisfactory"].contains(&id) {
        for character in read["characters"].as_array_mut().into_iter().flatten() { character["splits"] = true.into(); }
    }
    if let Some(tips) = tips().get(id) { read["tips"] = tips.clone(); }
    Ok(read)
}

/// What helps in the game itself, by editor: the trophies, the codes, the puzzles.
/// [{ title, lines: [[name, text]...] }]
fn tips() -> &'static Value {
    static TIPS: OnceLock<Value> = OnceLock::new();
    TIPS.get_or_init(|| serde_json::from_str(crate::data::text("save-editors/tips.json")).expect("the tips are valid"))
}

/// {"written": every file, "putBack": the files that go back to the console
/// together, "changes": what changed}
pub fn apply(id: &str, target: &Path, changes: &Value) -> Result {
    let result = (editor(id)?.apply)(target, changes)?;
    let together: Vec<&Value> = list(&result["written"]).iter().filter(|name| !name.text().to_lowercase().starts_with("backup")).collect();
    Ok(merge(&result, json!({ "putBack": together })))
}

pub fn catalog(id: &str) -> Result {
    Ok((editor(id)?.catalog)())
}

/// Dark Souls (userdata), Elden Ring and Nightreign (memory.dat), Lies of P
/// (ue4savegame.ps4.sav, .dpx.sav), Demon's Souls (USR-DATA), Resident Evil
/// (data000.bin, data001Slot.bin, data00-1.bin), God of War (memory.dat,
/// GOWRSAVE10, SAVEDATA), GTA VI (SARC0000, memory.dat), the first Resident Evil
/// games (SYSTEM.DAT, DATA0.DAT, savegame00.sav, savedata.bin,
/// VMC0.card), The Witcher 3 (Manual….sav), Devil May Cry (FILENAME.DAT,
/// DevilMayCry4.DAT), Wuchang (maingame0.sav), GTA: The Trilogy (GTA3sf1.sav).
fn save_file(name: &str) -> bool {
    let name = name.to_lowercase();
    common::userdata_number(&name).is_some() || resident_evil::slot_number(&name).is_some() || name == "memory.dat" || name == "usr-data" || gta6::is_save(&name) || rise_of_the_ronin::is_save(&name) || resident_evil_classics::is_save(&name) || witcher::is_save(&name) || wuchang::is_save(&name) || seven_days::is_save(&name) || seven_days_ps5::is_save(&name) || anvil::is_save(&name) || devil_may_cry::is_save(&name) || devil_may_cry_4::is_save(&name) || devil_may_cry_definitive::is_save(&name) || ac_chronicles::is_save(&name) || sparking_zero::is_save(&name) || kingdom_hearts_3::is_save(&name) || gta_trilogy::is_save(&name) || xenoverse::is_save(&name) || kingdom_come::is_save(&name) || palworld::is_save(&name) || sucker_punch::is_save(&name) || dying_light::is_save(&name) || name.starts_with("expedition_") && name.ends_with(".sav") || silent_hill::is_save(&name) || spider_man::is_save(&name) || forza::is_save(&name) || solo_leveling::is_save(&name) || dynasty_warriors::is_save(&name) || god_of_war::ragnarok::is_save(&name) || god_of_war::third::is_save(&name) || name.starts_with("ue4savegame.") && name.ends_with(".sav") && name.len() > 16
}

fn backup_file(name: &str) -> bool {
    name.to_lowercase().strip_prefix("backup").is_some_and(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
}

fn picture_kind(name: &str) -> Option<&'static str> {
    let name = name.to_lowercase();
    [("webp", ".webp"), ("png", ".png"), ("jpeg", ".jpg"), ("jpeg", ".jpeg")].into_iter().find(|(_, end)| name.ends_with(end)).map(|(kind, _)| kind)
}

/// The editors that open one file, a few folders down: they never open two slots together.
const ONE_FILE: [&str; 13] = [
    "xenoverse", "xenoverse-2", "dragon-ball-fighterz", "dragon-ball-kakarot", "pixeljunk-monsters-2", "clair-obscur", "captain-tsubasa-2",
    "midnight-suns", "satisfactory", "dying-light", "dying-light-enhanced", "dying-light-2", "dying-light-the-beast",
];

/// The files an edit may write. A userdata file opens its whole folder, so the
/// files around it count too; a renamed file is alone.
///
/// The slots of a Resident Evil are often one folder each, under the same one.
fn files_of(id: &str, target: &Path) -> Result<Vec<PathBuf>> {
    if id.starts_with("resident-evil") && !resident_evil_classics::owns(id) || ["onimusha-2", "monster-hunter-rise"].contains(&id) {
        return resident_evil::data_files(target);
    }
    if id == "gta-6" {
        return gta6::files_of(target);
    }
    if anvil::title(id).is_some() {
        return anvil::files_of(target);
    }
    if id == "seven-days-to-die" {
        return seven_days::files_of(target);
    }
    if id == "wuchang" {
        return wuchang::save_files(target);
    }
    if id == "seven-days-to-die-ps5" {
        return seven_days_ps5::files_of(target);
    }
    if id == "hogwarts-legacy" {
        return hogwarts::save_files(target);
    }
    if id.starts_with("kingdom-come") {
        return kingdom_come::files_of(target);
    }
    if id == "palworld" {
        return palworld::files_of(target);
    }
    if ONE_FILE.contains(&id) {
        return common::saves_under(target, &save_file, "No save of the game here.");
    }
    if files::is_file(target) && common::userdata_number(&files::name_of(target)).is_none() {
        return Ok(vec![target.into()]);
    }
    let folder = if files::is_file(target) { target.parent().unwrap_or(target) } else { target };
    Ok(files::entries(folder)?.into_iter().filter(|entry| entry.file && (save_file(&entry.name) || backup_file(&entry.name))).map(|entry| entry.path).collect())
}

/// In a decrypted workspace, the folder that holds the game's save files (the
/// workspace itself, or a folder a few levels down).
fn find_save_folder(root: &Path) -> Option<PathBuf> {
    let mut level = vec![root.to_path_buf()];
    for _ in 0..=FIND_DEPTH {
        let mut next = Vec::new();
        // GTA VI has a folder for each slot: they open together.
        let slots: Vec<&PathBuf> = level.iter().filter(|folder| files::entries(folder).is_ok_and(|entries| entries.iter().any(|entry| entry.file && gta6::is_save(&entry.name)))).collect();
        if let [first, _, ..] = slots[..] {
            return first.parent().map(Path::to_path_buf);
        }
        for folder in level {
            let Ok(entries) = files::entries(&folder) else { continue };
            if entries.iter().any(|entry| entry.file && save_file(&entry.name)) {
                return Some(folder);
            }
            next.extend(entries.into_iter().filter(|entry| entry.folder).map(|entry| entry.path));
        }
        level = next;
    }
    None
}

/// The folders under `root` that hold saves; each one is a save, or the slots of one.
fn save_folders(root: &Path) -> Vec<PathBuf> {
    let (mut level, mut found) = (vec![root.to_path_buf()], Vec::new());
    for _ in 0..=FIND_DEPTH {
        let mut next = Vec::new();
        for folder in level {
            let Ok(entries) = files::entries(&folder) else { continue };
            if entries.iter().any(|entry| entry.file && save_file(&entry.name)) { found.push(folder) }
            next.extend(entries.into_iter().filter(|entry| entry.folder).map(|entry| entry.path));
        }
        level = next;
    }
    found.truncate(MOST_CHOICES);
    found
}

/// What the player chose, as the saves this editor could open: one line for each, with what
/// it holds, or why it does not open.
fn choices(id: &str, chosen: &[PathBuf]) -> Vec<Value> {
    let mut targets: Vec<PathBuf> = Vec::new();
    let mut add = |path: PathBuf| if !targets.contains(&path) { targets.push(path) };
    for path in chosen {
        if files::is_file(path) {
            add(path.clone());
            continue;
        }
        let folders = save_folders(path);
        // The slots of some games are one folder each, and open together.
        let together = folders.len() > 1 && !ONE_FILE.contains(&id) && files_of(id, path).is_ok_and(|files| files.iter().filter_map(|file| file.parent()).collect::<std::collections::HashSet<_>>().len() > 1);
        if folders.len() < 2 || together { add(find_save_folder(path).unwrap_or_else(|| path.clone())) } else { folders.into_iter().for_each(&mut add) }
    }
    targets.truncate(MOST_CHOICES);
    let alone = targets.len() == 1;
    let mut lines: Vec<Value> = targets.iter().map(|target| match inspect(id, target) {
        Ok(found) => choice(id, target, target, &found),
        // Another file of the save was chosen: the right one is often beside it, or under the folder above.
        Err(error) => {
            let near = target.ancestors().skip(1).take(if files::is_file(target) && alone { 3 } else { 0 })
                .find_map(|folder| { let folder = find_save_folder(folder).unwrap_or_else(|| folder.into()); inspect(id, &folder).ok().map(|found| choice(id, target, &folder, &found)) });
            near.unwrap_or_else(|| json!({ "chosen": files::text(target), "target": files::text(target), "error": error.message }))
        }
    }).collect();
    // The most recent first; of two copies of the same time, the backup of the game comes after.
    lines.sort_by_key(|line| (line.key("error").truthy(), std::cmp::Reverse(line.key("time").as_i64().unwrap_or(0)), line.key("target").text().to_lowercase().contains("backup")));
    lines
}

fn choice(id: &str, chosen: &Path, target: &Path, found: &Value) -> Value {
    let file = files_of(id, target).ok().and_then(|files| files.into_iter().next()).unwrap_or_else(|| target.into());
    let stat = files::stat(&file);
    let time = stat.as_ref().and_then(|stat| stat.modified().ok()).and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |time| time.as_millis() as i64);
    let characters = list(&found["characters"]);
    let names: Vec<String> = characters.iter().take(4).map(|one| [one.key("name").text(), one.key("place").text()].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ")).collect();
    json!({ "chosen": files::text(chosen), "target": files::text(target), "file": files::name_of(&file), "names": names, "count": characters.len(), "size": stat.map_or(0, |stat| stat.len()), "time": time, "needsKeys": found["needsKeys"] == true })
}

impl App {
    fn editor_log(&self) -> PathBuf {
        self.places.data.join("logs").join("save-editor.log")
    }

    /// The log never stops an edit.
    fn editor_note(&self, line: &str) {
        let file = self.editor_log();
        let _ = files::make_folder(file.parent().unwrap());
        if files::stat(&file).is_some_and(|stat| stat.len() > LOG_LIMIT) {
            let _ = std::fs::rename(&file, file.with_extension("log.1"));
        }
        if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
            let _ = writeln!(log, "{} {line}", files::iso_now());
        }
    }

    pub(crate) fn save_editors_log(&self) -> String {
        let text = files::read_text(self.editor_log()).unwrap_or_default();
        let skipped = text.chars().count().saturating_sub(200_000);
        text.chars().skip(skipped).collect()
    }

    fn editor_backups(&self) -> PathBuf {
        self.places.data.join("save-editor").join("backups")
    }

    fn back_up(&self, id: &str, target: &Path) -> Result<PathBuf> {
        let folder = self.editor_backups().join(id).join(files::iso_now().replace([':', '.'], "-"));
        files::make_folder(&folder)?;
        for file in files_of(id, target)? {
            // The place of a file under the save folder is kept: two slots can share a name.
            let place = file.strip_prefix(target).ok().filter(|place| !place.as_os_str().is_empty()).map_or_else(|| PathBuf::from(files::name_of(&file)), Path::to_path_buf);
            let copy = folder.join(place);
            files::make_folder(copy.parent().unwrap_or(&folder))?;
            std::fs::copy(&file, copy)?;
        }
        Ok(folder)
    }

    // The pictures of the items: <data>/save-editor/pictures/<editor>/<name>.webp

    fn pictures_folder(&self, id: &str) -> Result<PathBuf> {
        Ok(self.places.data.join("save-editor").join("pictures").join(editor(id)?.id))
    }

    /// {name: the picture, ready for the page}
    fn pictures(&self, id: &str) -> Result {
        let mut found = Map::new();
        for entry in files::entries(&self.pictures_folder(id)?).unwrap_or_default().into_iter().filter(|entry| entry.file).take(MOST_PICTURES) {
            let Some((kind, data)) = picture_kind(&entry.name).zip(files::read(&entry.path).ok()) else { continue };
            let name = entry.path.file_stem().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
            found.insert(name, format!("data:image/{kind};base64,{}", BASE64.encode(data)).into());
        }
        Ok(found.into())
    }

    fn save_picture(&self, id: &str, options: &Value) -> Result {
        let name = options.key("name").text();
        let data = options.key("data").text().split_once(";base64,").filter(|(kind, _)| kind.starts_with("data:image/"));
        let (Some((kind, data)), true) = (data, !name.is_empty() && name.len() <= 120 && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')) else { bail!("This picture cannot be kept.") };
        let data = BASE64.decode(data).map_err(|_| Error::new("This picture cannot be kept."))?;
        let folder = self.pictures_folder(id)?;
        files::make_folder(&folder)?;
        // A web view that cannot write WebP gives a PNG.
        for extension in ["webp", "png"] {
            let _ = std::fs::remove_file(folder.join(name).with_extension(extension));
        }
        std::fs::write(folder.join(name).with_extension(if kind.ends_with("webp") { "webp" } else { "png" }), data)?;
        Ok(Value::Null)
    }

    pub(crate) fn save_editors_command(&self, name: &str, options: &Value) -> Result {
        let (id, target) = (options.key("editor").text(), path_of(options.key("target")));
        if id == "gta-6" {
            gta6::use_python(&self.python, &self.places.data);
        }
        if id == "dragon-ball-kakarot" {
            kakarot::use_folder(&self.places.data);
        }
        match name {
            "list" => Ok(editors().clone()),
            "catalog" => catalog(id),
            "inspect" => {
                let result = inspect(id, &target);
                let name = files::name_of(&target);
                self.editor_note(&match &result {
                    Ok(found) => format!("[{id}] opened {name}: {} character(s)", list(&found["characters"]).len()),
                    Err(error) => format!("[{id}] could not open {name}: {error}"),
                });
                result
            }
            "apply" => {
                editor(id)?;
                // Made for every edit; it only stays when the backups are on.
                let keep = self.keeps_backups();
                let kept = self.back_up(id, &target)?;
                let backup = files::text(&kept);
                let words = |list: &Value, between: &str| crate::js::list(list).iter().map(Js::text).collect::<Vec<_>>().join(between);
                match apply(id, &target, options.key("changes")) {
                    Ok(result) => {
                        let changes = words(&result["changes"], "; ");
                        let place = if keep { format!("backup in {backup}") } else { "no backup: they are off".into() };
                        self.editor_note(&format!("[{id}] saved {} ({place}): {}", words(&result["written"], ", "), if changes.is_empty() { "no change" } else { &changes }));
                        if !keep { let _ = files::remove_tree(&kept); }
                        Ok(merge(&result, json!({ "backup": if keep { backup.into() } else { Value::Null } })))
                    }
                    Err(error) => {
                        self.editor_note(&format!("[{id}] could not save: {error}"));
                        Err(error)
                    }
                }
            }
            "keys" if id == "dragon-ball-kakarot" => kakarot::keep_keys(&target, &path_of(options.key("save"))),
            "keys" => gta6::keep_keys(&target),
            "choices" => Ok(choices(editor(id)?.id, &list(options.key("targets")).iter().map(path_of).collect::<Vec<_>>()).into()),
            "find" => Ok(find_save_folder(&path_of(options)).map_or(Value::Null, |folder| files::text(folder).into())),
            "log" => Ok(self.save_editors_log().into()),
            "note" => {
                self.editor_note(&cut(options.text(), 500));
                Ok(Value::Null)
            }
            "show-backups" => {
                files::make_folder(self.editor_backups())?;
                self.host.open_path(&self.editor_backups()).map(|()| Value::Null)
            }
            "pictures" => self.pictures(id),
            "show-pictures" => {
                let folder = self.pictures_folder(id)?;
                files::make_folder(&folder)?;
                self.host.open_path(&folder).map(|()| Value::Null)
            }
            "picture-files" => {
                let mut level = vec![path_of(options.key("folder"))];
                let mut found: Vec<Value> = Vec::new();
                // The folder, and the folders in it.
                for _ in 0..2 {
                    let entries: Vec<_> = level.iter().filter_map(|folder| files::entries(folder).ok()).flatten().collect();
                    found.extend(entries.iter().filter(|entry| entry.file && picture_kind(&entry.name).is_some())
                        .map(|entry| json!({ "name": entry.path.file_stem().map(|name| name.to_string_lossy().into_owned()), "path": files::text(&entry.path) })));
                    level = entries.into_iter().filter(|entry| entry.folder).map(|entry| entry.path).collect();
                }
                found.truncate(MOST_PICTURES);
                Ok(found.into())
            }
            "read-picture" => {
                let path = path_of(options.key("path"));
                let kind = picture_kind(&files::name_of(&path)).ok_or_else(|| Error::new("This file is not a picture."))?;
                if files::stat(&path).is_none_or(|stat| stat.len() > BIGGEST_PICTURE) {
                    bail!("This picture is too big.");
                }
                Ok(format!("data:image/{kind};base64,{}", BASE64.encode(files::read(&path)?)).into())
            }
            "save-picture" => self.save_picture(id, options),
            "choose" if options.key("several").truthy() => Ok(self.choose_save(options).iter().map(files::text).collect::<Vec<_>>().into()),
            "choose" => Ok(self.choose_save(options).first().map_or(Value::Null, |path| files::text(path).into())),
            _ => unknown(&format!("save-editors:{name}")),
        }
    }

    fn choose_save(&self, options: &Value) -> Vec<PathBuf> {
        let kind = options.key("kind").text();
        if options.key("pictures").truthy() {
            return self.pick(Pick { title: crate::i18n::t("Choose the folder of the pictures"), folder: true, ..Default::default() });
        }
        if !options.key("file").truthy() {
            return self.pick(Pick { title: crate::i18n::t("Choose the decrypted save folder"), folder: true, ..Default::default() });
        }
        if kind.starts_with("gta6") {
            let filters = vec![(crate::i18n::t("Key file"), vec!["py", "json", "txt"]), (crate::i18n::t("All files"), Vec::new())];
            return self.pick(Pick { title: crate::i18n::t("Choose the key file"), filters, ..Default::default() });
        }
        if kind.starts_with("AT-Win64") {
            let filters = vec![("AT-Win64-Shipping.exe".to_string(), vec!["exe", "txt"]), (crate::i18n::t("All files"), Vec::new())];
            return self.pick(Pick { title: crate::i18n::t("Choose the program of the game…"), filters, ..Default::default() });
        }
        // userdata files have no extension: every file is shown for them.
        let known = match kind { "memory.dat" => Some("dat"), "ue4savegame" | "savegame00.sav" | "Manual….sav" => Some("sav"), "data….bin" | "savedata.bin" => Some("bin"), "SYSTEM.DAT" | "DATA0.DAT" | "FILENAME.DAT" | "DevilMayCry4.DAT" | "SDATA000.DAT" => Some("dat"), "save….whs" => Some("whs"), "VMC0.card" => Some("card"), _ => None };
        let mut filters: Vec<(String, Vec<&'static str>)> = known.map(|extension| (kind.into(), vec![extension])).into_iter().collect();
        filters.push((crate::i18n::t("All files"), Vec::new()));
        let title = crate::i18n::t("Choose the decrypted {0} file").replace("{0}", if kind.is_empty() { "save" } else { kind });
        self.pick(Pick { title, filters, multiple: options.key("several").truthy(), ..Default::default() })
    }
}

/// Command line of the editors, to use them without the app:
///     gte-cli editors | inspect <editor> <save> | catalog <editor>
///     gte-cli apply <editor> <save>   (JSON changes on standard input)
pub fn command_line(arguments: &[String]) -> Result {
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments[..] {
        ["editors"] => Ok(editors().clone()),
        ["inspect", id, save] => inspect(id, Path::new(save)),
        ["catalog", id] => catalog(id),
        ["apply", id, save] => {
            let text = std::io::read_to_string(std::io::stdin())?;
            let changes = serde_json::from_str(if text.trim().is_empty() { "{}" } else { &text }).map_err(|error| Error::new(error.to_string()))?;
            apply(id, Path::new(save), &changes)
        }
        _ => bail!("gte-cli editors | inspect <editor> <save> | catalog <editor> | apply <editor> <save> (JSON changes on standard input)"),
    }
}
