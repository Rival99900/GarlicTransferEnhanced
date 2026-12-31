//! Captain Tsubasa II: World Fighters. The save is the GameSaveData of the game,
//! where every thing of the shop is a name with 0 or 1.
use super::common::*;
use super::gvas::{Data, Props, Save};
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const CLASS: &str = "sky2.GameSaveData";
const RICH: i64 = 99_999_999;
const PLAYER: &str = "PlayerInformationSaveData";
const SHOP: &str = "InventorySaveData";
const TEAMS: &str = "TeamSaveData";
const MOVES: &str = "PlayerHaveMoveState";
const STORY: &str = "StoryModeSaveData";
const EPISODES: &str = "HasEndedEpisodeFlagList";
const ACTIONS: &str = "EAchievementType::IN_GAME_ACTION";
/// The moves of a player of the game, in the order of its list.
const OPENED: [&str; 5] = ["openFlag", "openDribbleMove", "openTackleMove", "openShootMove", "openAirShootMove"];
const SPECIAL: &str = "superMoveHaveFlag";
/// (what the game counts, its name, what every trophy is sure to need at most)
const COUNTERS: [(&str, &str, i64); 7] = [("ShootCnt", "Shots", 9_999), ("DribblWinCnt", "Dribbles won", 9_999), ("TackleWinCnt", "Tackles won", 9_999), ("SMoveUseCnt", "Special moves used", 9_999), ("PerfectSaveCnt", "Perfect saves", 9_999), ("GKDamageValueCnt", "Damage to the goalkeepers", 99_999_999), ("ChainLvSunCnt", "Highest chain", 9_999)];
/// (start of the name, category, name)
const KINDS: [(&str, &str, &str); 20] = [
    ("smv_shoot", "Special moves", "Special shot"), ("smv_air", "Special moves", "Special volley"), ("smv_dribble", "Special moves", "Special dribble"), ("smv_pass", "Special moves", "Special pass"),
    ("smv_tackle", "Special moves", "Special tackle"), ("smv_block", "Special moves", "Special block"), ("smv_save", "Special moves", "Special save"),
    ("mv_shoot", "Moves", "Shot"), ("mv_air", "Moves", "Volley"), ("mv_dribble", "Moves", "Dribble"), ("mv_tackle", "Moves", "Tackle"), ("mv_save", "Moves", "Save"),
    ("performance", "Celebrations", "Celebration"), ("h", "Hairstyles", "Hair"), ("m", "Glasses", "Glasses"), ("s", "Boots", "Boots"), ("team", "Kits and backgrounds", "Kit"), ("T0", "Music", "Music"),
    ("/Game/", "Kits and backgrounds", "Background"), ("", "Kits and backgrounds", "Item"),
];

/// "h001_hair_tsubasa" is ("Hairstyles", "Hair 1, Tsubasa").
fn shown(id: &str) -> (&'static str, String) {
    let (start, category, name) = KINDS.iter().find(|kind| id.starts_with(kind.0)).copied().unwrap_or(KINDS[KINDS.len() - 1]);
    let rest = if start == "/Game/" { id.rsplit('.').next().unwrap_or(id).trim_start_matches("T_ui_") } else { &id[start.len()..] };
    let combined = rest.contains("combi");
    let digits: String = rest.trim_start_matches(|letter: char| !letter.is_ascii_digit()).chars().take_while(char::is_ascii_digit).collect();
    let number = digits.trim_start_matches('0');
    let number = if number.is_empty() { "0" } else { number };
    let who = ["_hair_", "_megane_", "_spike_"].iter().find_map(|part| id.split_once(part)).map(|(_, who)| who).filter(|who| !who.chars().all(|letter| letter.is_ascii_digit()));
    let mut out = if start == "/Game/" { format!("{name} {}", rest.replace('_', " ")) } else { format!("{name} {number}{}", if combined { ", with a partner" } else { "" }) };
    if let Some(who) = who {
        let mut who = who.replace('_', " ");
        who[..1].make_ascii_uppercase();
        out.push_str(&format!(", {who}"));
    }
    (category, out)
}

fn read(path: &Path) -> Result<(PathBuf, Save)> {
    let mut last = None;
    for file in saves_under(path, &|name| name.starts_with("ue4savegame.") || name.eq_ignore_ascii_case("GameSaveData.sav"), "No ue4savegame.dpx.sav here: choose the decrypted folder sdimg_GameSaveData.")? {
        match files::read(&file).and_then(|data| Save::read(&data)) {
            Ok(save) if save.class.value.ends_with(CLASS) => return Ok((file, save)),
            Ok(_) => last = Some(Error::new("This is not the save of Captain Tsubasa II: choose sdimg_GameSaveData.")),
            Err(error) => last = Some(error),
        }
    }
    Err(last.unwrap_or_else(|| Error::new("No save here.")))
}

fn missing(what: &str) -> Error { Error::new(format!("This save has no {what}: play a little further, then try again.")) }

fn map<'a>(props: &'a Props, name: &str) -> &'a [(Data, Data)] { match props.get(name) { Some(Data::Map(pairs)) => pairs, _ => &[] } }

fn map_mut<'a>(props: &'a mut Props, name: &str) -> &'a mut [(Data, Data)] { match props.get_mut(name) { Some(Data::Map(pairs)) => pairs, _ => &mut [] } }

fn text(data: &Data) -> &str { if let Data::Text(text) = data { &text.value } else { "" } }

fn int(data: &Data) -> i64 { if let Data::Number(raw) = data { raw.as_slice().i32(0).unwrap_or(0).into() } else { 0 } }

fn small(value: i64) -> Data { Data::Number((value as i32).to_le_bytes().to_vec()) }

fn on_in(data: &Data) -> bool { matches!(data, Data::Bool(true)) }

/// (thing, owned)
fn shop(save: &Save) -> Vec<(&str, bool)> { save.props.props(SHOP).map(|part| map(part, SHOP)).unwrap_or_default().iter().map(|(id, many)| (text(id), int(many) > 0)).collect() }

fn counters(save: &Save) -> &[(Data, Data)] {
    save.props.props("AchievementSaveData").map(|part| map(part, "list")).unwrap_or_default().iter().find(|one| text(&one.0) == ACTIONS).map_or(&[], |one| if let Data::Props(part) = &one.1 { map(part, "list") } else { &[] })
}

fn teams(save: &Save) -> Vec<(i64, bool)> {
    save.props.props(TEAMS).map(|part| map(part, "normalTeamInfoList")).unwrap_or_default().iter().filter_map(|(id, team)| if let Data::Props(team) = team { Some((int(id), team.flag("openFlag"))) } else { None }).collect()
}

fn players(save: &Save) -> impl Iterator<Item = &Props> { save.props.props(TEAMS).into_iter().flat_map(|part| part.structs(MOVES)) }

fn sheet(file: &Path, save: &Save) -> Sheet {
    let mut sheet = Sheet { id: "game".into(), file: files::name_of(file), name: "Dream team".into(), panels_name: "Teams, story and trophies", ..Sheet::default() };
    let money = save.props.props(PLAYER).map_or(0, |part| part.number("PP") as i64);
    sheet.fields.push(labeled(field("PP", money, "Player", 0, RICH.max(money)), "PP (money of the shop)"));
    let counted = counters(save);
    for (key, label, most) in COUNTERS {
        if let Some((_, value)) = counted.iter().find(|one| text(&one.0) == key) { sheet.fields.push(labeled(field(key, int(value), "Counters of the trophies", 0, most.max(int(value))), label)) }
    }
    let (mut categories, mut add) = (Vec::new(), Map::new());
    for (id, owned) in shop(save) {
        let (category, name) = shown(id);
        if !categories.contains(&category) { categories.push(category) }
        if owned { sheet.items.push(single(id, id, &name, category)) } else { add.entry(category).or_insert_with(|| json!([])).as_array_mut().into_iter().for_each(|list| list.push(json!({ "id": id, "name": name, "category": category, "quantity": 1, "copies": 1 }))) }
    }
    sheet.add = categories;
    let teams = teams(save);
    sheet.panels.push(panel("teams", "Teams", teams.iter().map(|(id, open)| toggle(id, &format!("Team {id}"), *open)).collect(), "The teams of the matches against the console and friends."));
    let (moves, special, many) = players(save).fold((0, 0, 0), |(moves, special, many), player| (moves + usize::from(OPENED.iter().all(|flag| player.flag(flag))), special + usize::from(player.number(SPECIAL) as i64 == 255), many + 1));
    sheet.panels.push(panel("players", "Players", vec![noted(toggle("moves", "Every dribble, tackle, shot and volley", moves == many), &format!("{moves} of {many} players")), noted(toggle("special", "Every special move (to try)", special == many), &format!("{special} of {many} players"))], ""));
    let story = save.props.props(STORY).map(|part| map(part, EPISODES)).unwrap_or_default();
    let seen = story.iter().filter(|one| on_in(&one.1)).count();
    sheet.panels.push(panel("story", "Story", vec![noted(toggle("episodes", "Every episode finished (to try)", seen == story.len()), &format!("{seen} of {} episodes", story.len()))], "The matches of the story stay as they are. Finish the prologue in the game first."));

    let money = sheet.below(&[("PP", RICH)]);
    sheet.button("money", "Infinite money", "coin", "99,999,999 PP for the shop.", json!({ "fields": money }));
    let of = |wanted: &[&str]| Value::Array(add.iter().filter(|(category, _)| wanted.contains(&category.as_str())).flat_map(|(_, list)| crate::js::list(list).to_vec()).collect());
    sheet.button("look", "Every hairstyle, kit and celebration", "body", "For the player you create, with the ones of the extra content.", json!({ "add": of(&["Hairstyles", "Glasses", "Boots", "Celebrations", "Kits and backgrounds", "Music"]) }));
    sheet.button("moves", "Every move and special move of the shop", "star", "Shots, volleys, dribbles, tackles, blocks and saves for the player you create.", json!({ "add": of(&["Moves", "Special moves"]) }));
    let (teams, players, story) = (sheet.unticked(&["teams"]), sheet.unticked(&["players"]), sheet.unticked(&["story"]));
    sheet.button("teams", "Every team", "check", "All the teams of the game.", json!({ "panels": teams }));
    sheet.button("players", "Every move of every player", "legs", "The 200 players know all their moves.", json!({ "panels": players }));
    let all: Vec<(&str, i64)> = COUNTERS.iter().map(|one| (one.0, one.2)).collect();
    let trophies = sheet.below(&all);
    sheet.button("trophies", "Counters of the trophies", "trophy", "Shots, dribbles, tackles and saves: play one match, then the trophies come.", json!({ "fields": trophies }));
    sheet.button("story", "Every episode finished (to try)", "book", "Opens the whole story.", json!({ "panels": story }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes.".into());
    sheet
}

pub fn inspect(path: &Path) -> Result {
    let (file, save) = read(path)?;
    Ok(json!({ "editor": "captain-tsubasa-2", "characters": [sheet(&file, &save).json()] }))
}

/// The things of the shop, from the table of the names: the save has them all.
pub fn catalog() -> Value {
    let mut out: Map<String, Value> = Map::new();
    for id in crate::js::list(&serde_json::from_str::<Value>(crate::data::text("save-editors/captain-tsubasa-2.json")).unwrap()) {
        let (category, name) = shown(id.text());
        if let Value::Array(list) = out.entry(category).or_insert_with(|| json!([])) { list.push(offer(id.clone(), &name, 0, false)) }
    }
    Value::Object(out)
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut save) = read(path)?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        if key == "PP" {
            let part = save.props.props_mut(PLAYER).ok_or_else(|| missing("money"))?;
            let value = clamp(value, 0, RICH.max(part.number("PP") as i64), "PP")?;
            part.put("PP", "IntProperty", super::gvas::Extra::None, small(value));
            done.push(format!("PP = {value}"));
            continue;
        }
        let Some((_, label, most)) = COUNTERS.iter().find(|one| one.0 == key) else { bail!("Unknown value {key}.") };
        let counted = save.props.props_mut("AchievementSaveData").map(|part| map_mut(part, "list")).unwrap_or_default().iter_mut().find(|one| text(&one.0) == ACTIONS).and_then(|one| if let Data::Props(part) = &mut one.1 { map_mut(part, "list").iter_mut().find(|one| text(&one.0) == key) } else { None });
        let Some((_, now)) = counted else { return Err(missing(label)) };
        let value = clamp(value, 0, (*most).max(int(now)), label)?;
        *now = small(value);
        done.push(format!("{label} = {value}"));
    }
    let mut lines = Vec::new();
    let wanted = list(changes, "add").iter().map(|one| (one.key("id").text(), 1)).chain(list(changes, "remove").iter().map(|one| (one.text(), 0)));
    let part = save.props.props_mut(SHOP).map(|part| map_mut(part, SHOP)).unwrap_or_default();
    for (id, many) in wanted {
        let Some((_, now)) = part.iter_mut().find(|one| text(&one.0) == id) else { bail!("This save does not know {id}: update the game first.") };
        *now = small(many);
        lines.push(if many > 0 { added(&shown(id).1, None, 1) } else { format!("{} removed", shown(id).1) });
    }
    counted(&mut done, "Items", lines);
    let panels = changes.key("panels");
    let mut lines = Vec::new();
    for (key, value) in each(panels, "teams") {
        let teams = save.props.props_mut(TEAMS).map(|part| map_mut(part, "normalTeamInfoList")).unwrap_or_default();
        let Some((_, Data::Props(team))) = teams.iter_mut().find(|one| int(&one.0).to_string() == key) else { bail!("Unknown team {key}.") };
        team.put("openFlag", "BoolProperty", super::gvas::Extra::None, Data::Bool(on(value)));
        lines.push(format!("Team {key}: {}", yes(on(value))));
    }
    counted(&mut done, "Teams", lines);
    for (key, value) in each(panels, "players") {
        for player in save.props.props_mut(TEAMS).ok_or_else(|| missing("teams"))?.structs_mut(MOVES) {
            match key {
                "moves" => for flag in OPENED { player.set(flag, Data::Bool(on(value))); },
                "special" => { player.set(SPECIAL, Data::Number((if on(value) { 255u64 } else { 1 }).to_le_bytes().to_vec())); }
                _ => bail!("Unknown value {key}."),
            }
        }
        done.push(format!("{} of every player: {}", if key == "moves" { "Moves" } else { "Special moves" }, yes(on(value))));
    }
    for (key, value) in each(panels, "story") {
        if key != "episodes" { bail!("Unknown value {key}.") }
        for one in map_mut(save.props.props_mut(STORY).ok_or_else(|| missing("story"))?, EPISODES) { one.1 = Data::Bool(on(value)) }
        done.push(format!("Every episode finished: {}", yes(on(value))));
    }
    let written = keep(&file, &save.write(), |data| if Save::read(data)?.write() == data { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::super::gvas::{made, Prop};
    use super::*;

    fn whole(name: &str, value: i64) -> Prop { made::number(name, "IntProperty", (value as i32).to_le_bytes().to_vec()) }

    fn name(value: &str) -> Data { Data::Text(value.into()) }

    fn game() -> Vec<u8> {
        let player = || made::props(&[made::flag("openFlag", false), made::number(SPECIAL, "ByteProperty", vec![3]), made::flag("openDribbleMove", false), made::flag("openTackleMove", false), made::flag("openShootMove", false), made::flag("openAirShootMove", false)]);
        let object = |name: &str, all: &[Prop]| made::object(name, "Part", made::props(all));
        made::whole_save("/Script/sky2.GameSaveData", &made::props(&[
            object(PLAYER, &[whole("PP", 20)]),
            object(SHOP, &[made::pairs(SHOP, vec![(name("h001_hair_tsubasa"), small(1)), (name("smv_shoot_combi011"), small(0)), (name("performance022"), small(0)), (name("mv_save900"), small(0))])]),
            object("AchievementSaveData", &[made::pairs("list", vec![(name(ACTIONS), Data::Props(made::props(&[made::pairs("list", vec![(name("ShootCnt"), small(4))])])))])]),
            object(TEAMS, &[made::pairs("normalTeamInfoList", vec![(name("21"), Data::Props(made::props(&[made::flag("openFlag", false)])))]), made::list(MOVES, "PlayerHaveMoveState", vec![player(), player()])]),
            object(STORY, &[made::pairs(EPISODES, vec![(name("1489138217"), Data::Bool(false))])]),
        ]))
    }

    #[test]
    fn every_button_works() {
        let folder = tests_folder("captain-tsubasa-2");
        std::fs::write(folder.join("ue4savegame.dpx.sav"), game()).unwrap();
        for preset in crate::js::list(&inspect(&folder).unwrap()["characters"][0]["presets"]) {
            if preset["id"] != "teams" { apply(&folder, &preset["changes"]).unwrap(); }
        }
        let after = inspect(&folder).unwrap()["characters"][0].clone();
        assert!(crate::js::list(&after["presets"]).iter().all(|one| one["id"] == "teams"), "{}", after["presets"]);
        assert_eq!((after["fields"][0]["value"].as_i64(), after["fields"][1]["value"].as_i64()), (Some(RICH), Some(9_999)));
        let names: Vec<&str> = crate::js::list(&after["inventory"]).iter().map(|one| one["name"].text()).collect();
        assert_eq!(names, ["Hair 1, Tsubasa", "Special shot 11, with a partner", "Celebration 22", "Save 900"]);
        apply(&folder, &json!({ "remove": ["performance022"] })).unwrap();
        assert_eq!(inspect(&folder).unwrap()["characters"][0]["inventory"].as_array().unwrap().len(), 3);
        assert!(apply(&folder, &json!({ "add": [{ "id": "nothing" }] })).is_err());
    }
}
