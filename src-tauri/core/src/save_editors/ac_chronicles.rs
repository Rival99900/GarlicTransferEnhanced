//! Assassin's Creed Chronicles: China, India and Russia (ACCEP1, ACCEP2, ACC3
//! for the progress, Checkpoint*.acc for the sequence that is being played).
//!
//! GarlicTransfer Enhanced's own editor. The key was found by Rival99900 in his
//! own copies of the games. The rest names itself: these are the properties of
//! Unreal Engine 3, in files that always keep the same size.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use aes::cipher::{generic_array::GenericArray, BlockDecrypt, BlockEncrypt, KeyInit};
use aes::Aes256;
use serde_json::{json, Value};
use std::ops::Range;
use std::path::{Path, PathBuf};

const KEY: [u8; 32] = *b"(^4CY1_Nyp/__#HZIo1>)L>o-=bBkqh/";
const HEAD: usize = 0x10;
const PROGRESS: [&str; 3] = ["accep1", "accep2", "acc3"];
const BLOCK: usize = 16;
const MISSING: &str = "No ACCEP1, ACCEP2 or ACC3 here: choose the save SAVEDATA000 of the game.";

pub struct Game { id: &'static str, data: &'static str, name: &'static str }
const CHINA: Game = Game { id: "assassins-creed-chronicles-china", data: "china", name: "Shao Jun" };
const INDIA: Game = Game { id: "assassins-creed-chronicles-india", data: "india", name: "Arbaaz Mir" };
const RUSSIA: Game = Game { id: "assassins-creed-chronicles-russia", data: "russia", name: "Nikolai Orelov" };

macro_rules! game {
    ($module:ident, $game:ident) => {
        pub mod $module {
            pub fn inspect(path: &std::path::Path) -> crate::error::Result { super::inspect(&super::$game, path) }
            pub fn apply(path: &std::path::Path, changes: &serde_json::Value) -> crate::error::Result { super::apply(&super::$game, path, changes) }
        }
    };
}
game!(china, CHINA);
game!(india, INDIA);
game!(russia, RUSSIA);

/// The two modes a finished save has; finishing the second opens Plus Hard.
const MODES: [&str; 2] = ["Normal", "Plus"];
const BEST_SCORE: i64 = 9_999;
const STYLES: [(&str, &str); 4] = [
    ("ShadowStyleGoldCountForCostume", "Shadow"), ("SilencerStyleGoldCountForCostume", "Silencer"), ("AssassinStyleGoldCountForCostume", "Assassin"), ("BrawlerStyleGoldCountForCostume", "Brawler"),
];
const GOLD: i64 = 20;
/// (key, name in the save, label, highest, god mode)
const BODY: [(&str, &str, &str, i64, i64); 2] = [("health", "CurrentHitPoints", "Health", 1_000_000, 100_000), ("helix", "ShadowResourceLevel", "Helix (shadow) energy", 1_000_000, 100_000)];
const AMMO: i64 = 999;
const GADGETS: [(&str, &str); 6] = [("NoiseArrow", "Noise darts"), ("Firecracker", "Firecrackers"), ("ThrowingKnife", "Throwing knives"), ("Chakram", "Chakrams"), ("SmokeBomb", "Smoke bombs"), ("Rifle", "Rifle ammunition")];
const KINDS: [(&str, &str); 3] = [("AnimusShard", "Animus shards"), ("TreasureChest", "chests"), ("EagleSyncPoint", "synchronisation points")];

fn is_progress(name: &str) -> bool { PROGRESS.contains(&name.to_lowercase().as_str()) }
fn is_checkpoint(name: &str) -> bool { let name = name.to_lowercase(); name.starts_with("checkpoint") && name.ends_with(".acc") }
pub fn is_save(name: &str) -> bool { is_progress(name) || is_checkpoint(name) }

/// What is known to be hidden in each sequence: [{kind: [name...]}...]
fn hidden(game: &Game) -> Vec<Value> { crate::js::list(&table("ac-chronicles").0[game.data]).to_vec() }

fn open(data: &[u8]) -> Result<Vec<u8>> {
    let mut clear = data.to_vec();
    let plain = |clear: &[u8]| clear.get(HEAD..HEAD + 0x200).is_some_and(|start| find(start, b"Property\0", 0).is_some());
    if !plain(&clear) && clear.len().is_multiple_of(BLOCK) {
        let cipher = Aes256::new(&KEY.into());
        clear[HEAD..].as_chunks_mut::<BLOCK>().0.iter_mut().for_each(|block| cipher.decrypt_block(GenericArray::from_mut_slice(block)));
    }
    if !plain(&clear) { bail!("This is not a save of Assassin's Creed Chronicles.") }
    Ok(clear)
}

fn close(mut clear: Vec<u8>) -> Vec<u8> {
    let cipher = Aes256::new(&KEY.into());
    clear[HEAD..].as_chunks_mut::<BLOCK>().0.iter_mut().for_each(|block| cipher.encrypt_block(GenericArray::from_mut_slice(block)));
    clear
}

// ---- The properties of Unreal Engine 3 ----

fn text_at(data: &[u8], at: usize) -> Result<(String, usize)> {
    let size = data.u32(at)? as usize;
    let text = data.get(at + 4..).and_then(|rest| rest.get(..size)).filter(|text| text.last() == Some(&0)).ok_or_else(|| Error::new("The names of this save cannot be read."))?;
    Ok((String::from_utf8_lossy(&text[..size - 1]).into_owned(), at + 4 + size))
}

fn text(name: &str) -> Vec<u8> { [&(name.len() as u32 + 1).to_le_bytes()[..], name.as_bytes(), &[0]].concat() }

/// One property, and where its value is.
struct Prop { name: String, value: Range<usize> }

/// The properties from `at` to "None", and where that ends.
fn props(data: &[u8], mut at: usize) -> Result<(Vec<Prop>, usize)> {
    let mut found = Vec::new();
    loop {
        let (name, next) = text_at(data, at)?;
        if name == "None" { return Ok((found, next)) }
        let (kind, next) = text_at(data, next)?;
        let size = data.u32(next)? as usize;
        at = next + 8;
        if ["StructProperty", "ByteProperty"].contains(&kind.as_str()) { at = text_at(data, at)?.1 }
        let end = at + if kind == "BoolProperty" { 1 } else { size };
        if !kind.ends_with("Property") || end > data.len() { bail!("The values of this save cannot be read.") }
        found.push(Prop { name, value: at..end });
        at = end;
    }
}

fn prop(name: &str, kind: &str, value: &[u8]) -> Vec<u8> { [text(name), text(kind), (value.len() as u32).to_le_bytes().to_vec(), vec![0; 4], value.to_vec()].concat() }

fn texts(data: &[u8], range: &Range<usize>) -> Result<Vec<String>> {
    let mut at = range.start + 4;
    (0..data.u32(range.start)?).map(|_| { let (one, next) = text_at(data, at)?; at = next; Ok(one) }).collect()
}

fn text_list(list: &[String]) -> Vec<u8> { [(list.len() as u32).to_le_bytes().to_vec(), list.iter().flat_map(|one| text(one)).collect()].concat() }

// ---- The sequences ----

/// A sequence: its properties, its numbers and where each one is.
struct Level { block: Range<usize>, modes: Vec<String>, found: Vec<(String, Vec<String>)>, stats: Vec<(String, usize)> }

impl Level {
    fn stat(&self, name: &str) -> Option<usize> { self.stats.iter().find(|stat| stat.0 == name).map(|stat| stat.1) }
    fn has(&self, kind: &str, name: &str) -> bool { self.found.iter().any(|(known, names)| known == kind && names.iter().any(|one| one == name)) }
}

fn levels(data: &[u8]) -> Result<Vec<Level>> {
    const STATS: &[u8] = b"SerialiseDataBuffer\0";
    const EMPTY: &[u8] = b"\xff\xff\xff\xff\x05\0\0\0None\0";
    let (mut all, mut from) = (Vec::new(), 0);
    while let Some(at) = find(data, STATS, from) {
        // An object starts with a number, then its properties.
        let (numbers, end) = props(data, at - 4)?;
        let stop = at - 8;
        let start = match all.last() {
            Some(_) => from + 4,
            None if data[..stop].ends_with(EMPTY) => stop - 9,
            None => find(data, b"CompletedGameModes\0", 0).filter(|found| *found < stop).ok_or_else(|| Error::new("The sequences of this save cannot be read."))? - 4,
        };
        let (lines, block_end) = props(data, start)?;
        if block_end != stop { bail!("The sequences of this save cannot be read.") }
        let mut level = Level { block: start..block_end, modes: Vec::new(), found: Vec::new(), stats: Vec::new() };
        for line in lines {
            match line.name.as_str() {
                "CompletedGameModes" => level.modes = texts(data, &line.value)?,
                "CollectedCollectibles" => {
                    let mut at = line.value.start + 4;
                    for _ in 0..data.u32(line.value.start)? {
                        let (parts, next) = props(data, at)?;
                        let [kind, names] = &parts[..] else { bail!("The collectibles of this save cannot be read.") };
                        level.found.push((text_at(data, kind.value.start)?.0, texts(data, &names.value)?));
                        at = next;
                    }
                }
                _ => bail!("This save has a value this editor does not know ({}).", line.name),
            }
        }
        let Some(list) = numbers.first() else { bail!("The numbers of this save cannot be read.") };
        let mut at = list.value.start + 4;
        for _ in 0..data.u32(list.value.start)? {
            let (parts, next) = props(data, at)?;
            let [name, value] = &parts[..] else { bail!("The numbers of this save cannot be read.") };
            level.stats.push((text_at(data, name.value.start)?.0, value.value.start));
            at = next;
        }
        all.push(level);
        from = end;
    }
    if all.is_empty() { bail!("No sequence in this save.") }
    Ok(all)
}

fn level_block(level: &Level) -> Vec<u8> {
    let found: Vec<u8> = level.found.iter().flat_map(|(kind, names)| [prop("CollectibleType", "NameProperty", &text(kind)), prop("CollectedNames", "ArrayProperty", &text_list(names)), text("None")].concat()).collect();
    let found = [(level.found.len() as u32).to_le_bytes().to_vec(), found].concat();
    let mut block = prop("CompletedGameModes", "ArrayProperty", &text_list(&level.modes));
    if !level.found.is_empty() { block.extend(prop("CollectedCollectibles", "ArrayProperty", &found)) }
    block.extend(text("None"));
    block
}

/// The file keeps its size: what is put in takes the place of the zeros of its end.
fn replace(data: &mut Vec<u8>, range: Range<usize>, block: &[u8]) -> Result<()> {
    let size = data.len();
    data.splice(range, block.iter().copied());
    if data.len() > size && data[size..].iter().any(|byte| *byte != 0) { bail!("This save has no room left.") }
    data.resize(size, 0);
    Ok(())
}

// ---- The sequence that is being played ----

/// The health and the gadgets: (key, label, where it is, a number with a comma)
fn now(data: &[u8]) -> Vec<(String, String, usize, bool)> {
    let mut found = Vec::new();
    let Some(pouch) = find(data, b"GadgetPouchArchetypes\0", 0) else { return found };
    for (key, name, label, ..) in BODY {
        // The player is the one just before the gadgets; the enemies have a health too.
        let name = text(name);
        let near = (pouch.saturating_sub(600)..pouch).rev().find(|at| data[*at..].starts_with(&name));
        if let Some(at) = near { found.push((key.into(), label.into(), at + name.len() + text("FloatProperty").len() + 8, true)) }
    }
    let mut at = pouch;
    while let Some(next) = find(data, b"GadgetPouchArchetypes\0", at) {
        let Ok((parts, _)) = props(data, next - 4) else { break };
        let value = |name: &str| parts.iter().find(|part| part.name == name).map(|part| part.value.clone());
        if let (Some(kind), Some(ammo)) = (value("GadgetPouchArchetypes"), value("Ammo")) {
            // A byte more can come before the name of an object.
            if let Some((key, label)) = GADGETS.iter().find(|(key, _)| find(&data[kind.clone()], key.as_bytes(), 0).is_some()) {
                if !found.iter().any(|one| one.0 == *key) { found.push((key.to_string(), label.to_string(), ammo.start, false)) }
            }
        }
        at = next + 1;
    }
    found
}

fn files_in(path: &Path) -> Result<(PathBuf, Option<PathBuf>)> {
    let folder = if files::is_file(path) { path.parent().unwrap_or(path) } else { path };
    let progress = saves_under(folder, &is_progress, MISSING)?.remove(0);
    let beside = files::entries(progress.parent().unwrap_or(folder))?.into_iter().find(|entry| entry.file && is_checkpoint(&entry.name)).map(|entry| entry.path);
    Ok((progress, beside))
}

fn real(data: &[u8], at: usize) -> i64 { data.f32(at).map_or(0, |value| value as i64) }

fn inspect(game: &Game, path: &Path) -> Result {
    let (file, checkpoint) = files_in(path)?;
    let data = open(&files::read(&file)?)?;
    let levels = levels(&data)?;
    let name = files::name_of(&file);
    let done = levels.iter().filter(|level| !level.modes.is_empty()).count();
    let mut sheet = Sheet { id: name.clone(), file: name, name: game.name.into(), place: format!("{done} sequences finished out of {}", levels.len()), panels_name: "Sequences", ..Sheet::default() };
    let mut god = serde_json::Map::new();
    let mut shots = serde_json::Map::new();
    if let Some(data) = checkpoint.as_ref().and_then(|file| files::read(file).ok()).and_then(|data| open(&data).ok()) {
        for (key, label, at, comma) in now(&data) {
            let value = if comma { real(&data, at) } else { data.i32(at).unwrap_or(0).into() };
            let most = BODY.iter().find(|body| body.0 == key);
            sheet.fields.push(labeled(field(&key, value, "The sequence you are in", 0, most.map_or(AMMO, |body| body.3).max(value)), &label));
            let (wanted, into) = match most { Some(body) => (body.4, &mut god), None => (AMMO, &mut shots) };
            if value < wanted { into.insert(key, wanted.into()); }
        }
    }
    let number = |at: usize| format!("Sequence {}", at + 1);
    let scores = levels.iter().enumerate().filter_map(|(at, level)| { let value = real(&data, level.stat("LevelScore")?); Some(entry(at, &number(at), value, 0, 999_999.max(value))) }).collect();
    sheet.panels.push(panel("scores", "Best score", scores, "The score of a sequence gives its upgrade of health or of gadgets in the game."));
    let mut modes = Vec::new();
    for (at, level) in levels.iter().enumerate() { for (mode, name) in MODES.iter().enumerate() { modes.push(toggle(format!("{at}-{mode}"), &format!("{}: {name}", number(at)), level.modes.iter().any(|one| one == name))) } }
    sheet.panels.push(panel("modes", "Finished modes", modes, "Every sequence finished in Plus opens the Plus Hard mode."));
    let styles: Vec<Value> = STYLES.iter().filter_map(|(key, label)| {
        let total: i64 = levels.iter().filter_map(|level| level.stat(key)).map(|at| i64::from(data.i32(at).unwrap_or(0))).sum();
        levels[0].stat(key)?;
        Some(toggle(key, &format!("{label}: {GOLD} gold medals in each sequence ({total} now)"), total >= GOLD * levels.len() as i64))
    }).collect();
    if !styles.is_empty() { sheet.panels.push(panel("styles", "Gold medals of the styles", styles, "The game counts them for its outfits.")) }
    let hidden = hidden(game);
    let found = levels.iter().enumerate().filter_map(|(at, level)| {
        let here = hidden.get(at)?;
        let known: Vec<(&str, &str)> = KINDS.iter().flat_map(|(kind, _)| crate::js::list(&here[*kind]).iter().map(|name| (*kind, name.text()))).collect();
        let of = |kind: &str| known.iter().filter(|one| one.0 == kind).count();
        let what: Vec<String> = KINDS.iter().filter(|(kind, _)| of(kind) > 0).map(|(kind, label)| format!("{} {label}", of(kind))).collect();
        (!known.is_empty()).then(|| toggle(at, &format!("{}: {}", number(at), what.join(", ")), known.iter().all(|(kind, name)| level.has(kind, name))))
    }).collect();
    sheet.panels.push(panel("found", "Collectibles", found, "The ones this editor knows: a few may be missing."));
    sheet.button("god", "God mode", "shield", "For the sequence you are in: a very long health and Helix bar. Save at a checkpoint first. Not tried in the game yet.", json!({ "fields": god }));
    sheet.button("ammo", "999 of each gadget", "flask", "For the sequence you are in.", json!({ "fields": shots }));
    let low: serde_json::Map<String, Value> = levels.iter().enumerate().filter(|(_, level)| level.stat("LevelScore").is_some_and(|at| real(&data, at) < BEST_SCORE)).map(|(at, _)| (at.to_string(), BEST_SCORE.into())).collect();
    sheet.button("scores", "Best score everywhere", "star", "9,999 points in every sequence: the upgrades of health and gadgets come with the score.", if low.is_empty() { json!({}) } else { json!({ "panels": { "scores": low } }) });
    for (id, name, icon, note, panel) in [
        ("modes", "Every sequence finished", "key", "In Normal and in Plus: every sequence can be chosen, and Plus Hard opens.", "modes"), ("styles", "Gold medals for every outfit", "sword", "Twenty gold medals of each style in each sequence.", "styles"),
        ("found", "Every known collectible", "trophy", "The shards, the chests and the synchronisation points.", "found"),
    ] {
        let panels = sheet.unticked(&[panel]);
        sheet.button(id, name, icon, note, json!({ "panels": panels }));
    }
    let sum = |name: &str| levels.iter().filter_map(|level| level.stat(name)).map(|at| i64::from(data.i32(at).unwrap_or(0))).sum::<i64>();
    sheet.about.push(json!(["Time in the sequences", hours(sum("PlayedForTime"))]));
    sheet.about.push(json!(["Enemies killed", sum("EnemiesKilled")]));
    Ok(json!({ "editor": game.id, "characters": [sheet.json()] }))
}

pub fn catalog() -> Value { json!({}) }

fn apply(game: &Game, path: &Path, changes: &Value) -> Result {
    let (file, checkpoint) = files_in(path)?;
    let mut data = open(&files::read(&file)?)?;
    let mut all = levels(&data)?;
    let (mut done, mut written) = (Vec::new(), Vec::new());
    let panels = changes.key("panels");
    let sequence = |key: &str| key.parse::<usize>().ok().filter(|at| *at < all.len()).ok_or_else(|| Error::new(format!("Unknown sequence {key}.")));
    let mut lines = Vec::new();
    for (key, value) in each(panels, "scores") {
        let at = sequence(key)?;
        let value = clamp(value, 0, MOST, "Score")?;
        if let Some(place) = all[at].stat("LevelScore") { data.set(place, &(value as f32).to_le_bytes())? }
        lines.push(format!("Sequence {}: {value} points", at + 1));
    }
    counted(&mut done, "Scores", std::mem::take(&mut lines));
    for (key, _) in each(panels, "styles").filter(|(_, value)| on(value)) {
        let Some((key, label)) = STYLES.iter().find(|style| style.0 == key) else { bail!("Unknown style {key}.") };
        for at in all.iter().filter_map(|level| level.stat(key)) { let now = i64::from(data.i32(at)?); data.put32(at, now.max(GOLD))? }
        done.push(format!("{label}: {GOLD} gold medals in each sequence"));
    }
    let mut touched = std::collections::BTreeSet::new();
    let mut modes = Vec::new();
    for (key, value) in each(panels, "modes") {
        let (at, mode) = key.split_once('-').ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
        let (at, mode) = (sequence(at)?, mode.parse::<usize>().ok().filter(|mode| *mode < MODES.len()).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?);
        modes.push((at, MODES[mode], on(value)));
    }
    let mut found = Vec::new();
    for (key, _) in each(panels, "found").filter(|(_, value)| on(value)) { found.push(sequence(key)?) }
    for (at, mode, wanted) in modes {
        all[at].modes.retain(|one| one != mode);
        if wanted { all[at].modes.push(mode.into()) }
        touched.insert(at);
        lines.push(format!("Sequence {}, {mode}: {}", at + 1, yes(wanted)));
    }
    counted(&mut done, "Finished modes", std::mem::take(&mut lines));
    let hidden = hidden(game);
    for at in found {
        for (kind, _) in KINDS {
            for name in hidden.get(at).map(|level| crate::js::list(&level[kind])).unwrap_or_default() {
                if all[at].has(kind, name.text()) { continue }
                match all[at].found.iter_mut().find(|one| one.0 == kind) { Some((_, names)) => names.push(name.string()), None => all[at].found.push((kind.into(), vec![name.string()])) }
            }
        }
        touched.insert(at);
        lines.push(format!("Sequence {}: collectibles found", at + 1));
    }
    counted(&mut done, "Collectibles", lines);
    // From the end: what comes before stays where it is.
    for at in touched.iter().rev() { replace(&mut data, all[*at].block.clone(), &level_block(&all[*at]))? }
    if !done.is_empty() {
        let count = all.len();
        written.extend(crate::js::list(&keep(&file, &close(data), |data| if levels(&open(data)?)?.len() == count { Ok(()) } else { bail!("A sequence is missing.") })?).iter().cloned());
    }
    if let (Some(file), true) = (checkpoint, each(changes, "fields").next().is_some()) {
        let mut data = open(&files::read(&file)?)?;
        let places = now(&data);
        for (key, value) in each(changes, "fields") {
            let Some((_, label, at, comma)) = places.iter().find(|place| place.0 == key) else { bail!("Unknown value {key}.") };
            let value = clamp(value, 0, MOST, label)?;
            if *comma { data.set(*at, &(value as f32).to_le_bytes())? } else { data.put32(*at, value)? }
            done.push(format!("{label} = {value}"));
        }
        let count = places.len();
        written.extend(crate::js::list(&keep(&file, &close(data), |data| if now(&open(data)?).len() == count { Ok(()) } else { bail!("A value is missing.") })?).iter().cloned());
    }
    if done.is_empty() { bail!("There is nothing to change.") }
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(values: &[(&str, u32)]) -> Vec<u8> {
        let list: Vec<u8> = values.iter().flat_map(|(name, value)| [prop("StatName", "NameProperty", &text(name)), prop("ValStorage", "IntProperty", &value.to_le_bytes()), text("None")].concat()).collect();
        [vec![0xff; 4], prop("SerialiseDataBuffer", "ArrayProperty", &[(values.len() as u32).to_le_bytes().to_vec(), list].concat()), text("None")].concat()
    }

    #[test]
    fn a_new_save_gets_everything_and_keeps_its_size() {
        let folder = tests_folder("chronicles");
        let sequence = [[vec![0xff; 4], text("None")].concat(), stats(&[("EnemiesKilled", 3), ("LevelScore", 100f32.to_bits()), ("PlayedForTime", 90), ("ShadowStyleGoldCountForCostume", 1)])].concat();
        let mut data = [vec![0x21, 0, 0, 0], vec![0; 12], vec![0xff; 4], prop("bSubtitles", "IntProperty", &[1, 0, 0, 0]), text("None"), sequence.clone(), sequence].concat();
        data.extend(prop("TotalPlayTime", "FloatProperty", &[0, 0, 128, 63]));
        data.resize(32_000, 0);
        std::fs::write(folder.join("ACCEP2"), close(data)).unwrap();
        let pouch = |name: &str, ammo: u32| [prop("GadgetPouchArchetypes", "ObjectProperty", &text(name)), prop("Ammo", "IntProperty", &ammo.to_le_bytes()), text("None")].concat();
        let mut point = [vec![0; 16], prop("CurrentHitPoints", "FloatProperty", &8f32.to_le_bytes()), prop("CurrentHitPoints", "FloatProperty", &5f32.to_le_bytes()), prop("ShadowResourceLevel", "FloatProperty", &2f32.to_le_bytes()), pouch("GADGET_Chakram.ChakramGadget_Pouch", 2), pouch("GADGET_X.SmokeBombGadget_Pouch", 1)].concat();
        point.resize(8_000, 0);
        std::fs::write(folder.join("Checkpoint.acc"), close(point)).unwrap();
        let read = || inspect(&INDIA, &folder).unwrap()["characters"][0].clone();
        let one = read();
        let values = |one: &Value| crate::js::list(&one["fields"]).iter().map(|field| field["value"].as_i64().unwrap()).collect::<Vec<_>>();
        assert_eq!((values(&one), one["place"].text()), (vec![5, 2, 2, 1], "0 sequences finished out of 2"));
        for preset in crate::js::list(&one["presets"]) { apply(&INDIA, &folder, &preset["changes"]).unwrap(); }
        let after = read();
        assert!(crate::js::list(&after["presets"]).is_empty(), "{}", after["presets"]);
        assert_eq!((values(&after), after["place"].text()), (vec![100_000, 100_000, 999, 999], "2 sequences finished out of 2"));
        assert_eq!((std::fs::metadata(folder.join("ACCEP2")).unwrap().len(), std::fs::metadata(folder.join("Checkpoint.acc")).unwrap().len()), (32_000, 8_000));
        let data = open(&std::fs::read(folder.join("ACCEP2")).unwrap()).unwrap();
        assert!(find(&data, b"TotalPlayTime\0", 0).is_some());
        apply(&INDIA, &folder, &json!({ "panels": { "modes": { "0-1": 0 } } })).unwrap();
        assert_eq!(levels(&open(&std::fs::read(folder.join("ACCEP2")).unwrap()).unwrap()).unwrap()[0].modes, ["Normal"]);
    }
}
