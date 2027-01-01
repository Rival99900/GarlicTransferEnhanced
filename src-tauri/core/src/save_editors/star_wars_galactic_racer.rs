//! Star Wars: Galactic Racer: the career (GriffinSave), the run (GriffinRun) and the scenario.
//!
//! GarlicTransfer Enhanced's own editor. An Unreal Engine save whose parts are kept in
//! lists of bytes; `DataHash` is the MD5 of these parts, one after the other. What can
//! be unlocked comes from the saves of a tester, with the names players see in the game.
use super::common::*;
use super::gvas::{Data, Props, Save};
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use md5::{Digest, Md5};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const ID: &str = "star-wars-galactic-racer";
const META: &str = "MetaProgressionData";
const UNLOCKS: &str = "UnlockSystemData";
const RUN: &str = "CampaignRunData";
const HASH: &str = "DataHash";
const VEHICLES: [&str; 4] = ["Car", "Plane", "Bike", "Skimmer"];
/// The six places of a vehicle, in the order of the save.
const PLACES: [&str; 6] = ["Cornering", "Afterburner", "Resilience", "Ramjet", "Battery", "Special"];
const BEST_STAT: i64 = 10;
/// The health of a whole vehicle.
const HEALTH: i64 = 8;
const CREDITS: i64 = 999_999;
/// (key, label, its name in the save, the most)
const CAREER: [(&str, &str, &str, i64); 2] = [("tuning", "Tuning points", "TuningPointsToSpend", 999), ("kits", "Kit points", "KitPointsToSpend", 9_999)];
const CARRIED: i64 = 99_999;
const RACE: [(&str, &str, &str, i64); 2] = [("credits", "Credits", "Credits", CREDITS), ("health", "Vehicle health", "PlayerVehicleHealth", HEALTH)];

fn data() -> &'static Value {
    static DATA: OnceLock<Table> = OnceLock::new();
    &DATA.get_or_init(|| table(ID)).0
}

/// What the career holds or not: a name, and what people call it.
fn groups() -> impl Iterator<Item = (&'static str, &'static [Value])> {
    data()["unlocks"].as_object().into_iter().flatten().map(|(title, all)| (title.as_str(), crate::js::list(all)))
}
fn bought() -> &'static [Value] { crate::js::list(&data()["bought"]) }
fn upgrades(place: usize) -> &'static [Value] { crate::js::list(&data()["upgrades"][place]) }

/// The texts of the unlocks: the first list lasts, the two after it are for the run and the editions.
struct Names { all: Vec<String>, rest: Vec<u8> }

impl Names {
    fn read(data: &[u8]) -> Result<Self> {
        let mut at = 5;
        let all = (0..data.u32(1)?).map(|_| {
            let size = data.u32(at)? as usize;
            let text = data.get(at + 4..at + 4 + size).filter(|text| text.last() == Some(&0)).ok_or_else(|| Error::new("The unlocks of this save cannot be read."))?;
            at += 4 + size;
            Ok(String::from_utf8_lossy(&text[..size - 1]).into_owned())
        }).collect::<Result<_>>()?;
        Ok(Self { all, rest: data[at..].to_vec() })
    }

    fn write(&self) -> Vec<u8> {
        let names = self.all.iter().flat_map(|one| [&(one.len() as u32 + 1).to_le_bytes()[..], one.as_bytes(), &[0]].concat());
        [0].into_iter().chain((self.all.len() as u32).to_le_bytes()).chain(names).chain(self.rest.iter().copied()).collect()
    }
}

/// The run: two names, the size of what follows, then its values and the objects it is made of.
struct Race { before: Vec<u8>, size: i64, props: Props, rest: Vec<u8> }

impl Race {
    fn read(data: &[u8]) -> Result<Self> {
        const EMPTY: usize = 4;
        let first = 4 + data.u32(0)? as usize;
        let at = first + 4 + data.u32(first)? as usize + EMPTY;
        let size = i64::from(data.u32(at)?);
        let (props, rest) = Save::inside_whole(data.get(at + 4..).unwrap_or(&[]))?;
        Ok(Self { before: data[..at].to_vec(), size: size - Save::pack(&props, &[]).len() as i64, props, rest })
    }

    fn write(&self) -> Vec<u8> {
        let props = Save::pack(&self.props, &[]);
        [&self.before[..], &((self.size + props.len() as i64) as u32).to_le_bytes(), &[0], &props, &self.rest].concat()
    }

    fn vehicles(&self) -> impl Iterator<Item = &Props> { self.props.props("playerRacer").and_then(|one| one.props("Build")).into_iter().flat_map(|build| build.structs("VehicleBuilds")) }
}

enum Part { Career { props: Props, rest: Vec<u8>, names: Names }, Race(Race) }
struct Game { whole: Save, part: Part }

impl Game {
    fn read(raw: &[u8]) -> Result<Self> {
        let whole = Save::read(raw)?;
        let part = if let Some(data) = bytes(&whole, META) {
            let (props, rest) = Save::inside_whole(data)?;
            Part::Career { props, rest, names: Names::read(bytes(&whole, UNLOCKS).unwrap_or(&[]))? }
        } else if let Some(data) = bytes(&whole, RUN) { Part::Race(Race::read(data)?) } else { bail!("This is not a save of Star Wars: Galactic Racer.") };
        Ok(Self { whole, part })
    }

    fn write(mut self) -> Vec<u8> {
        match &self.part {
            Part::Career { props, rest, names } => {
                self.whole.props.set(META, Data::Bytes([&[0], &Save::pack(props, rest)[..]].concat()));
                self.whole.props.set(UNLOCKS, Data::Bytes(names.write()));
            }
            Part::Race(race) => { self.whole.props.set(RUN, Data::Bytes(race.write())); }
        }
        let sum = sum(&self.whole);
        self.whole.props.set(HASH, Data::Text(sum.as_str().into()));
        self.whole.write()
    }
}

fn bytes<'a>(save: &'a Save, name: &str) -> Option<&'a [u8]> { if let Some(Data::Bytes(data)) = save.props.get(name) { Some(data) } else { None } }

fn sum(save: &Save) -> String {
    let mut sum = Md5::new();
    for prop in &save.props.0 { if let Data::Bytes(data) = &prop.data { sum.update(data) } }
    sum.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

fn read(path: &Path) -> Result<(PathBuf, Game)> {
    let is_save = |name: &str| { let name = name.to_lowercase(); name.starts_with("ue4savegame.") && name.ends_with(".sav") };
    let file = file_of(path, &is_save, "No ue4savegame.dpx.sav here: choose the GriffinSave folder for the career, or GriffinRun for the run.")?;
    let game = Game::read(&files::read(&file)?)?;
    Ok((file, game))
}

fn ints(data: Option<&Data>) -> Vec<i64> { if let Some(Data::List(all)) = data { all.iter().map(|one| if let Data::Number(raw) = one { raw.i32(0).map_or(0, i64::from) } else { 0 }).collect() } else { Vec::new() } }
fn texts(data: Option<&Data>) -> HashSet<&str> { if let Some(Data::List(all)) = data { all.iter().filter_map(|one| if let Data::Text(text) = one { Some(text.value.as_str()) } else { None }).collect() } else { HashSet::new() } }

fn career(file: &str, props: &Props, names: &Names) -> Value {
    let mut sheet = Sheet { id: "career".into(), file: file.into(), name: "Career".into(), place: format!("{} things unlocked", names.all.len()), panels_name: "Unlocks", ..Sheet::default() };
    for (key, label, name, most) in CAREER { let now = props.number(name) as i64; sheet.fields.push(labeled(field(key, now, "Career", 0, most.max(now)), label)); }
    if let Some(last) = props.props("LastCampaignRunOutcome") {
        let now = last.number("CarryoverCredits") as i64;
        sheet.fields.push(noted(labeled(field("carried", now, "Career", 0, CARRIED.max(now)), "Carry-over credits"), "Given at the start of the next run."));
    }
    for (vehicle, state) in props.structs("BaseVehicleStates").enumerate() {
        for (place, now) in ints(state.get("StartingStatForSlot")).into_iter().enumerate().take(PLACES.len()) {
            sheet.fields.push(labeled(field(&format!("{vehicle}.{place}"), now, VEHICLES.get(vehicle).copied().unwrap_or("Vehicle"), 0, BEST_STAT.max(now)), PLACES[place]));
        }
    }
    let held: HashSet<&str> = names.all.iter().map(String::as_str).collect();
    for (title, all) in groups() {
        let entries = all.iter().map(|one| toggle(one[0].text(), one[1].text(), held.contains(one[0].text()))).collect();
        sheet.panels.push(panel(title, title, entries, match title {
            "Racer styles" | "Favors" => "Each has three ranks. The names of the last ones are worked out from the others: if one stays closed in the game, play on, the rest works.",
            "Campaign" => "Vehicles, planets, shops, backers and perks. The planets have the names their makers gave them.",
            _ => "",
        }));
    }
    let owned = texts(props.get("CustomisationPurchased"));
    sheet.panels.push(panel("bought", "Bought in the garage", bought().iter().map(|one| toggle(one[0].text(), one[1].text(), owned.contains(one[0].text()))).collect(), "What the kit points buy. Unlock it in the other lists too."));

    let points = sheet.below(&[("tuning", 999), ("kits", 9_999), ("carried", CARRIED)]);
    sheet.button("money", "All the points and credits", "coin", "999 tuning points, 9,999 kit points and 99,999 credits for the next run.", json!({ "fields": points }));
    let keys: Vec<String> = sheet.fields.iter().filter_map(|one| one["key"].as_str()).filter(|key| key.contains('.')).map(str::to_string).collect();
    let best = sheet.below(&keys.iter().map(|key| (key.as_str(), BEST_STAT)).collect::<Vec<_>>());
    sheet.button("stats", "Every vehicle at its best", "star", "10 in everything for the car, the plane, the bike and the skimmer.", json!({ "fields": best }));
    for (id, name, icon, note, panels) in [
        ("styles", "Every racer style and favor", "crown", "The 14 styles and the 20 favors at rank 3.", &["Racer styles", "Favors"][..]),
        ("campaign", "Every vehicle, planet, shop and track", "map", "Also the backers and the perks. Your place in the story does not move.", &["Campaign", "Tracks"][..]),
        ("looks", "Every kit, livery and colour", "shirt", "Unlocked and bought in the garage.", &["Vehicle kits", "Liveries", "Colours", "Finishes", "bought"][..]),
    ] {
        let off = sheet.unticked(panels);
        sheet.button(id, name, icon, note, json!({ "panels": off }));
    }
    sheet.warnings.push("Close the game before you copy the save. The GriffinRun folder has the credits and the upgrades of the run in progress.".into());
    sheet.json()
}

/// The level of each place of a vehicle of the run.
fn levels(vehicle: &Props) -> Vec<i64> { vehicle.structs("UpgradeSlots").map(|slot| slot.number("PowerLevel") as i64).collect() }

fn race(file: &str, race: &Race) -> Value {
    let mut sheet = Sheet { id: "run".into(), file: file.into(), name: "Run in progress".into(), panels_name: "Upgrades", ..Sheet::default() };
    sheet.place = race.props.text("Tour").rsplit('.').next().unwrap_or("").replace("CAM_Tour", "Tour ").replace("CAM_SCEN_", "Scenario ").replace("_Tour", "").replace('_', " ");
    for (key, label, name, most) in RACE { if race.props.get(name).is_some() { let now = race.props.number(name) as i64; sheet.fields.push(labeled(field(key, now, "Run", i64::from(key == "health"), most.max(now)), label)); } }
    let (mut best, mut changed) = (Map::new(), 0);
    for (vehicle, build) in race.vehicles().enumerate() {
        let mut top = Map::new();
        let entries = levels(build).into_iter().enumerate().take(PLACES.len()).map(|(place, now)| {
            let all = upgrades(place);
            let names: Vec<String> = all.iter().map(|one| format!("Level {}", one["level"])).collect();
            let at = all.iter().position(|one| one["level"] == now);
            if at != Some(all.len() - 1) && all.last().is_some_and(|one| one["level"].as_i64() > Some(now)) { top.insert(place.to_string(), json!(all.len() - 1)); changed += 1; }
            choice(place, PLACES[place], at, &names.iter().map(String::as_str).collect::<Vec<_>>())
        }).collect();
        let title = build.text("BuildArchetype").rsplit("::").next().unwrap_or("Vehicle").to_string();
        sheet.panels.push(panel(&vehicle.to_string(), &title, entries, ""));
        if !top.is_empty() { best.insert(vehicle.to_string(), Value::Object(top)); }
    }
    let rich = sheet.below(&[("credits", CREDITS)]);
    sheet.button("money", "Credits", "coin", "999,999 credits for this run.", json!({ "fields": rich }));
    let whole = sheet.below(&[("health", HEALTH)]);
    sheet.button("health", "Repaired vehicle", "heart", "Full health.", json!({ "fields": whole }));
    if changed > 0 { sheet.button("upgrades", "Best upgrades on every vehicle", "star", "The best level of each place that the game itself gives to a racer.", json!({ "panels": best })); }
    if rivals(race).any(|one| levels(one).iter().any(|level| *level > 0)) { sheet.button("rivals", "Rivals without upgrades", "flag", "The other racers of this run go back to level 0: much easier to beat.", json!({ "rivals": true })); }
    sheet.json()
}

const OTHERS: [&str; 2] = ["OpponentRacers", "NarrativeOpponentRacers"];
fn rivals(race: &Race) -> impl Iterator<Item = &Props> { OTHERS.iter().flat_map(|name| race.props.structs(name)).filter_map(|one| one.props("Build")).flat_map(|build| build.structs("VehicleBuilds")) }

fn fit(vehicle: &mut Props, place: usize, level: usize) -> Result<()> {
    let Some(one) = upgrades(place).get(level) else { bail!("Unknown upgrade.") };
    let Some(slot) = vehicle.structs_mut("UpgradeSlots").nth(place) else { bail!("This vehicle has no such place.") };
    let number = |key: &str| Data::from(one[key].as_i64().unwrap_or(0));
    for (name, value) in [("UserFacingStatIncrease", number("level")), ("PowerLevel", number("level")), ("StacksToApply", number("stacks")), ("CreditsValue", number("worth")), ("TunesetToApply", Data::Text(one["tune"].text().into())), ("AuthoredUpgrade", Data::Text(one["part"].text().into())), ("IsStackingTuneset", Data::Bool(one["tune"].text().ends_with("_Max")))] { slot.set(name, value); }
    let total: i64 = levels(vehicle).iter().sum();
    vehicle.set("PowerLevel", total.into());
    Ok(())
}

pub fn inspect(path: &Path) -> Result {
    let (file, game) = read(path)?;
    let file = files::name_of(&file);
    let one = match &game.part { Part::Career { props, names, .. } => career(&file, props, names), Part::Race(one) => race(&file, one) };
    Ok(json!({ "editor": ID, "characters": [one] }))
}

pub fn catalog() -> Value { json!({}) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut game) = read(path)?;
    let (mut done, mut lines) = (Vec::new(), Vec::new());
    match &mut game.part {
        Part::Career { props, names, .. } => {
            for (key, value) in each(changes, "fields") {
                if let Some((_, label, name, most)) = CAREER.iter().find(|one| one.0 == key) {
                    let value = clamp(value, 0, *most.max(&(props.number(name) as i64)), label)?;
                    props.set(name, value.into());
                    done.push(format!("{label} = {value}"));
                } else if let (Some(last), "carried") = (props.props_mut("LastCampaignRunOutcome"), key) {
                    let value = clamp(value, 0, CARRIED.max(last.number("CarryoverCredits") as i64), "Carry-over credits")?;
                    last.set("CarryoverCredits", value.into());
                    last.set("bIsValid", Data::Bool(true));
                    done.push(format!("Carry-over credits = {value}"));
                } else {
                    let (vehicle, place) = key.split_once('.').and_then(|(one, two)| Some((one.parse::<usize>().ok()?, two.parse::<usize>().ok()?))).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
                    let Some(Data::Number(raw)) = props.structs_mut("BaseVehicleStates").nth(vehicle).and_then(|one| one.list_mut("StartingStatForSlot")).and_then(|all| all.get_mut(place)) else { bail!("Unknown value {key}.") };
                    let value = clamp(value, 0, BEST_STAT.max(raw.i32(0)?.into()), "Vehicle")?;
                    raw.put32(0, value)?;
                    lines.push(format!("{} {} = {value}", VEHICLES.get(vehicle).unwrap_or(&""), PLACES.get(place).unwrap_or(&"")));
                }
            }
            let panels = changes.key("panels");
            for (title, all) in groups() {
                for (key, value) in each(panels, title) {
                    let Some(one) = all.iter().find(|one| one[0] == key) else { bail!("Unknown unlock {key}.") };
                    names.all.retain(|name| name != key);
                    if on(value) { names.all.push(key.into()) }
                    lines.push(format!("{}: {}", one[1].text(), yes(on(value))));
                }
            }
            for (key, value) in each(panels, "bought") {
                let (Some(one), Some(list)) = (bought().iter().find(|one| one[0] == key), props.list_mut("CustomisationPurchased")) else { bail!("Unknown part {key}.") };
                list.retain(|name| !matches!(name, Data::Text(name) if name.value == key));
                if on(value) { list.push(Data::Text(key.into())) }
                lines.push(format!("{}: {}", one[1].text(), yes(on(value))));
            }
        }
        Part::Race(race) => {
            for (key, value) in each(changes, "fields") {
                let Some((_, label, name, most)) = RACE.iter().find(|one| one.0 == key) else { bail!("Unknown value {key}.") };
                let value = clamp(value, i64::from(key == "health"), *most.max(&(race.props.number(name) as i64)), label)?;
                race.props.set(name, value.into());
                done.push(format!("{label} = {value}"));
            }
            let panels = changes.key("panels");
            let mut vehicles: Vec<&mut Props> = race.props.props_mut("playerRacer").and_then(|one| one.props_mut("Build")).into_iter().flat_map(|build| build.structs_mut("VehicleBuilds")).collect();
            for (at, vehicle) in vehicles.iter_mut().enumerate() {
                for (key, value) in each(panels, &at.to_string()) {
                    let place = key.parse::<usize>().ok().filter(|place| *place < PLACES.len()).ok_or_else(|| Error::new("Unknown upgrade."))?;
                    let level = clamp(value, 0, upgrades(place).len() as i64 - 1, PLACES[place])? as usize;
                    fit(vehicle, place, level)?;
                    lines.push(format!("{} {}: level {}", VEHICLES.get(at).unwrap_or(&""), PLACES[place], upgrades(place)[level]["level"]));
                }
            }
            if changes.key("rivals") == true {
                for name in OTHERS {
                    for vehicle in race.props.structs_mut(name).filter_map(|one| one.props_mut("Build")).flat_map(|build| build.structs_mut("VehicleBuilds")) {
                        for place in 0..levels(vehicle).len().min(PLACES.len()) { fit(vehicle, place, 0)?; }
                    }
                }
                done.push("Rivals: level 0".into());
            }
        }
    }
    counted(&mut done, "Unlocks and upgrades", lines);
    if done.is_empty() { bail!("There is nothing to change.") }
    let written = keep(&file, &game.write(), |data| { let game = Game::read(data)?; if sum(&game.whole) == game.whole.props.text(HASH) { Ok(()) } else { bail!("The sum of the save is wrong.") } })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::super::gvas::made;
    use super::*;

    fn whole(props: &[super::super::gvas::Prop]) -> Vec<u8> { [&[0], &Save::pack(&made::whole(&made::props(props)), &[0; 4])[..]].concat() }
    fn int(name: &str, value: i32) -> super::super::gvas::Prop { made::number(name, "IntProperty", value.to_le_bytes().to_vec()) }
    fn text(name: &str) -> Vec<u8> { [&(name.len() as u32 + 1).to_le_bytes()[..], name.as_bytes(), &[0]].concat() }

    fn written(folder: &Path, parts: Vec<(&str, Vec<u8>)>) {
        let mut all: Vec<_> = parts.into_iter().map(|(name, data)| made::bytes(name, data)).collect();
        all.push(made::text(HASH, ""));
        std::fs::write(folder.join("ue4savegame.dpx.sav"), made::whole_save("/Script/Griffin.CampaignMetaSaveData", &made::props(&all))).unwrap();
    }

    fn every_button(folder: &Path) -> Value {
        let one = inspect(folder).unwrap()["characters"][0].clone();
        for preset in crate::js::list(&one["presets"]) { apply(folder, &preset["changes"]).unwrap(); }
        inspect(folder).unwrap()["characters"][0].clone()
    }

    #[test]
    fn a_career_gets_everything() {
        let folder = tests_folder("galactic-racer");
        let vehicle = made::props(&[made::numbers("StartingStatForSlot", &[0, 1, 0, 0, 2, 0])]);
        let meta = whole(&[int("TuningPointsToSpend", 3), int("KitPointsToSpend", 4), made::names("CustomisationPurchased", &[bought()[0][0].text()]), made::list("BaseVehicleStates", "State", vec![vehicle.clone(), vehicle]), made::object("LastCampaignRunOutcome", "Outcome", made::props(&[made::flag("bIsValid", false), int("CarryoverCredits", 0)]))]);
        let first = "Unlock.VO.Cam.InitialWelcomePlayed";
        written(&folder, vec![(UNLOCKS, [&[0, 1, 0, 0, 0], &text(first)[..], &[0; 4]].concat()), (META, meta)]);
        let after = every_button(&folder);
        assert!(after["presets"].as_array().unwrap().is_empty(), "{after}");
        assert_eq!((after["fields"][2]["value"].as_i64(), after["fields"].as_array().unwrap().len()), (Some(CARRIED), 15));
        let Part::Career { names, .. } = read(&folder).unwrap().1.part else { panic!() };
        assert_eq!((names.all[0].as_str(), names.rest), (first, vec![0; 4]), "what the editor does not know stays");
        let key = groups().next().unwrap().1[0][0].text();
        apply(&folder, &json!({ "panels": { "Racer styles": { key: 0 } } })).unwrap();
        assert_eq!(crate::js::list(&inspect(&folder).unwrap()["characters"][0]["presets"]).len(), 1);
    }

    #[test]
    fn a_run_gets_its_upgrades() {
        let folder = tests_folder("galactic-racer-run");
        let slot = |level: i32| made::props(&[int("UserFacingStatIncrease", level), made::text("TunesetToApply", "None"), made::flag("IsStackingTuneset", false), int("StacksToApply", 1), int("PowerLevel", level), made::number("CreditsValue", "DoubleProperty", vec![0; 8]), made::text("AuthoredUpgrade", "None")]);
        let racer = |level: i32| made::props(&[made::object("Build", "Build", made::props(&[made::list("VehicleBuilds", "One", vec![made::props(&[made::text("BuildArchetype", "EVehicleArchetype::Car"), made::list("UpgradeSlots", "Slot", vec![slot(level); 6]), int("PowerLevel", 0)])])]))]);
        let props = whole(&[int("Credits", 10), int("PlayerVehicleHealth", 2), made::object("playerRacer", "Racer", racer(0)), made::list("OpponentRacers", "Racer", vec![racer(1); 2])]);
        let objects = vec![7; 9];
        written(&folder, vec![(RUN, [text("None"), text("/Script/Griffin.CampaignRun"), vec![0; 4], (props.len() as u32).to_le_bytes().to_vec(), props, objects.clone()].concat())]);
        let after = every_button(&folder);
        assert!(after["presets"].as_array().unwrap().is_empty(), "{after}");
        let game = read(&folder).unwrap().1;
        let data = bytes(&game.whole, RUN).unwrap();
        assert_eq!(data.u32(45).unwrap() as usize + 49 + objects.len(), data.len(), "the size of the run follows");
        assert!(data.ends_with(&objects));
    }
}
