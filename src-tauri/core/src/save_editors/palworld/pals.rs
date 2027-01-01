//! Every Pal a player owns, one by one: with them, in the Palbox, at the bases,
//! in the Dimensional Pal Storage and in the Global Palbox.
//!
//! The numbers of a Pal and the names of the lists come from PalStudio by oMaN-Rod
//! (GPL-3.0), which knows the game up to version 1.1.
use super::*;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;

const PARTY: &str = "party";
const PALBOX: &str = "palbox";
const DIMENSION: &str = "dimension";
const GLOBAL: &str = "global";
/// The two storages with a file of their own: the letter of their Pals.
const OUTSIDE: [(&str, &str, char); 2] = [(DIMENSION, "Dimensional Pal Storage", 'd'), (GLOBAL, "Global Palbox", 'g')];
/// The Global Palbox is next to every world.
const GLOBAL_FILE: &str = "GlobalPalStorage";
const DIMENSION_END: &str = "_dps";
const WORLD: char = 'w';

const ALPHA: &str = "BOSS_";
const GENDERS: [&str; 3] = ["None", "Male", "Female"];
const GENDER: &str = "EPalGenderType";
const SKILL: &str = "EPalWazaID::";
const WORK: &str = "EPalWorkSuitability";
/// In the order of the table and of the page.
const WORKS: [&str; 13] = ["EmitFlame", "Watering", "Seeding", "GenerateElectricity", "Handcraft", "Collection", "Deforest", "Mining", "OilExtraction", "ProductMedicine", "Cool", "Transport", "MonsterFarm"];
/// What the books of the game add to a work, at most.
const WORK_MOST: i64 = 9;
const SKILLS_MOST: usize = 3;
const PASSIVES_MOST: usize = 4;
const NAME_MOST: usize = 24;
const COPIES: usize = 100;
/// The game gives four; the save holds many more, and each one makes the partner skill stronger.
const STARS_MOST: i64 = 254;

pub fn is_global(name: &str) -> bool { name.eq_ignore_ascii_case(GLOBAL_FILE) }

pub fn is_dimension(part: &str) -> bool { part.strip_suffix(DIMENSION_END).is_some_and(is_number) }

/// The Pals, the passive skills and the active skills of the game.
fn tables() -> &'static Value {
    static TABLE: OnceLock<Table> = OnceLock::new();
    &TABLE.get_or_init(|| table("palworld-pals")).0
}

fn known(list: &str, id: &str) -> Option<&'static Value> {
    static KNOWN: OnceLock<HashMap<&'static str, HashMap<String, &'static Value>>> = OnceLock::new();
    KNOWN.get_or_init(|| ["kinds", "passives", "skills", "skins"].into_iter().map(|list| (list, crate::js::list(&tables()[list]).iter().map(|row| (row[0].text().to_ascii_lowercase(), row)).collect())).collect()).get(list)?.get(&id.to_ascii_lowercase()).copied()
}

/// Its kind, without what makes it an alpha.
fn kind_of(pal: &Props) -> &str {
    let id = pal.text("CharacterID");
    match id.get(..ALPHA.len()) { Some(start) if start.eq_ignore_ascii_case(ALPHA) => &id[ALPHA.len()..], _ => id }
}

fn is_alpha(pal: &Props) -> bool { kind_of(pal).len() < pal.text("CharacterID").len() }

fn is_there(pal: &Props) -> bool { !["", "None"].contains(&pal.text("CharacterID")) }

fn in_order(pal: &Props, name: &str) -> Vec<String> {
    match pal.get(name) { Some(Data::List(list)) => list.iter().filter_map(|one| match one { Data::Text(text) => Some(text.value.trim_start_matches(SKILL).to_string()), _ => None }).filter(|one| one != "None").collect(), _ => Vec::new() }
}

fn health_name(pal: &Props) -> &'static str { if pal.get("Hp").is_none() && pal.get("HP").is_some() { "HP" } else { "Hp" } }

fn works_of(pal: &Props) -> Vec<i64> {
    WORKS.iter().map(|work| pal.structs("GotWorkSuitabilityAddRankList").find(|one| one.text("WorkSuitability").trim_start_matches(WORK).trim_start_matches("::") == *work).map_or(0, |one| whole(one, "Rank"))).collect()
}

/// The health at the top, as the game counts it (thousandths).
fn top_health(pal: &Props) -> Option<i64> {
    let base = known("kinds", kind_of(pal))?[4].as_f64()?;
    let part = |name: &str| whole(pal, name) as f64;
    let (level, big) = (part("Level").max(1.0), if is_alpha(pal) || pal.flag("IsRarePal") { 1.2 } else { 1.0 });
    let start = (500.0 + 5.0 * level + base * 0.5 * level * (1.0 + part("Talent_HP") * 0.003) * big).floor();
    let awake = if pal.flag("bIsAwakening") { 1.1 } else { 1.0 };
    Some((start * (1.0 + (part("Rank").max(1.0) - 1.0) * 0.05) * (1.0 + part("Rank_HP") * 0.03) * awake).floor() as i64 * 1000)
}

fn most_food(pal: &Props) -> i64 { known("kinds", kind_of(pal)).and_then(|row| row[7].as_i64()).unwrap_or(150) }

fn is_ill(pal: &Props) -> bool {
    pal.number("PalReviveTimer") > 0.0 || !["", "EPalBaseCampWorkerSickType::None"].contains(&pal.text("WorkerSick")) || !["", "EPalStatusPhysicalHealthType::Healthful"].contains(&pal.text("PhysicalHealth"))
}

/// Like new: calm, fed, on its feet.
fn heal(pal: &mut Props) {
    for name in ILL { pal.remove(name); }
    put_float(pal, "SanityValue", 100.0);
    let food = most_food(pal);
    put_float(pal, "FullStomach", food as f32);
    if let Some(top) = top_health(pal) { set_health(pal, top) }
}

fn set_health(pal: &mut Props, value: i64) {
    let name = health_name(pal);
    let value = Data::Number(value.to_le_bytes().to_vec());
    match pal.props_mut(name) {
        Some(health) => health.put("Value", "Int64Property", Extra::None, value),
        None => {
            let mut health = Props::default();
            health.put("Value", "Int64Property", Extra::None, value);
            pal.put(name, "StructProperty", Extra::Struct("FixedPoint64".into(), [0; 16]), Data::Props(health));
        }
    }
}

/// The name of its species, or of a person.
fn called(pal: &Props) -> String { known("kinds", kind_of(pal)).map_or_else(|| pal_name(kind_of(pal)), |row| row[1].string()) }

/// A Pal as the page shows it.
fn shown(id: String, place: &str, slot: i64, pal: &Props) -> Value {
    let numbers = |list: &[(&str, &str)]| list.iter().map(|(name, _)| whole(pal, name)).collect::<Vec<_>>();
    let kind = known("kinds", kind_of(pal)).map_or_else(|| kind_of(pal).to_string(), |row| row[0].string());
    json!({ "id": id, "box": place, "slot": slot, "kind": kind, "name": called(pal), "nick": pal.text("NickName"), "level": whole(pal, "Level").max(1),
        "gender": GENDERS.iter().position(|one| pal.text("Gender").ends_with(&format!("::{one}"))).unwrap_or(0), "alpha": i64::from(is_alpha(pal)), "lucky": i64::from(pal.flag("IsRarePal")), "awake": i64::from(pal.flag("bIsAwakening")),
        "stars": (whole(pal, "Rank") - 1).max(0), "talents": numbers(&TALENTS), "souls": numbers(&SOULS), "trust": whole(pal, "FriendshipPoint"),
        "skin": match pal.text("SkinName") { "None" => "", name => name }, "skills": in_order(pal, "EquipWaza"), "learned": in_order(pal, "MasteredWaza"), "passives": in_order(pal, "PassiveSkillList"), "work": works_of(pal),
        "health": pal.props(health_name(pal)).map_or(0, |one| whole(one, "Value")) / 1000, "food": if pal.get("FullStomach").is_some() { pal.number("FullStomach").round() as i64 } else { most_food(pal) },
        "calm": if pal.get("SanityValue").is_some() { pal.number("SanityValue").round() as i64 } else { 100 }, "ill": is_ill(pal), "raw": packed(pal) })
}

/// A Pal as text, for a save that is opened later: its values as the game writes them, packed.
const PACKED: &str = "pal:";

fn packed(pal: &Props) -> String {
    let mut packer = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    let data = packer.write_all(&Save::pack(pal, &[])).and_then(|()| packer.finish()).unwrap_or_default();
    format!("{PACKED}{}", BASE64.encode(data))
}

fn unpacked(text: &str) -> Result<Props> {
    const MOST: u64 = 1 << 20;
    let broken = || Error::new("This Pal could not be read: take it again from its save.");
    let data = BASE64.decode(text).map_err(|_| broken())?;
    let mut plain = Vec::new();
    flate2::read::ZlibDecoder::new(&data[..]).take(MOST).read_to_end(&mut plain).map_err(|_| broken())?;
    let (pal, _) = Save::inside(&plain)?;
    if !is_there(&pal) { return Err(broken()) }
    Ok(pal)
}

/// Where the Pals of the world are: (number of the box, id on the page, name)
fn boxes(player: &Save, level: &Save) -> Result<Vec<(Guid, String, String)>> {
    const WORKERS: usize = 98;
    let mine = Boxes::of(player)?;
    let mut found: Vec<_> = [(mine.party, PARTY, "Party"), (mine.storage, PALBOX, "Palbox")].into_iter().filter_map(|(number, id, name)| Some((number?, id.to_string(), name.to_string()))).collect();
    if let Some(Data::Map(bases)) = world_of(level)?.get("BaseCampSaveData") {
        for (at, (_, base)) in bases.iter().enumerate() {
            let Data::Props(base) = base else { continue };
            if let Some(number) = base.props("WorkerDirector").and_then(raw).and_then(|raw| raw.at(WORKERS).ok()) { found.push((number, format!("base{}", at + 1), format!("Base {}", at + 1))) }
        }
    }
    Ok(found)
}

/// The Pals of a storage with its own file.
fn outside(file: &Save) -> impl Iterator<Item = (usize, &Props)> { file.props.structs("SaveParameterArray").enumerate().filter_map(|(at, slot)| Some((at, slot.props("SaveParameter")?))) }

fn files_of_player(folder: &Folder, name: &str) -> [Option<PathBuf>; 2] {
    let of = |wanted: &dyn Fn(&str) -> bool| folder.names.iter().find(|name| wanted(name)).map(|name| folder.path.join(name));
    [of(&|one| one.eq_ignore_ascii_case(&format!("{name}{DIMENSION_END}"))), of(&is_global)]
}

/// The Pals, their boxes, and the lists they choose from.
pub fn page(folder: &Folder, name: &str, player: &Save, level: &Save) -> Result<Value> {
    let uid = player.props.props("SaveData").and_then(|data| number(data, "PlayerUId")).ok_or_else(odd)?;
    let boxes = boxes(player, level)?;
    let mut pals = Vec::new();
    for (key, value) in people(level)? {
        let Some(someone) = Someone::read(value) else { continue };
        let pal = someone.values()?;
        let (Some((number_of, slot)), Some(id)) = (kept_in(pal), key_number(key, "InstanceId")) else { continue };
        if is_player(pal) || !is_there(pal) { continue }
        let place = boxes.iter().find(|one| one.0 == number_of).map(|one| one.1.as_str());
        // The bases are shared: their Pals can belong to another player of the guild.
        if place.is_none() && number(pal, "OwnerPlayerUId") != Some(uid) { continue }
        pals.push(shown(format!("{WORLD}{}", hex::encode(id)), place.unwrap_or("other"), slot, pal));
    }
    let slots = |number: &Guid| container(level, number).map_or(0, |one| whole(one, "SlotNum"));
    let mut shelves: Vec<Value> = boxes.iter().map(|(number, id, name)| json!({ "id": id, "name": name, "slots": slots(number) })).collect();
    if pals.iter().any(|pal| pal["box"] == "other") { shelves.push(json!({ "id": "other", "name": "Elsewhere", "slots": 0 })) }
    // The Global Palbox is the same for everybody: `global` gives it once.
    if let Some((shelf, more)) = stored(files_of_player(folder, name)[0].as_deref(), OUTSIDE[0]) { shelves.push(shelf); pals.extend(more) }
    pals.sort_by_cached_key(|pal| (shelves.iter().position(|one| one["id"] == pal["box"]), pal["slot"].as_i64()));
    Ok(json!({ "boxes": shelves, "list": pals }))
}

/// A storage with its own file: its box, and its Pals.
fn stored(file: Option<&Path>, (id, label, letter): (&str, &str, char)) -> Option<(Value, Vec<Value>)> {
    let file = open(file?).ok()?;
    let mut size = 0;
    let pals = outside(&file).inspect(|_| size += 1).filter(|(_, pal)| is_there(pal)).map(|(at, pal)| shown(format!("{letter}{at}"), id, at as i64, pal)).collect();
    Some((json!({ "id": id, "name": label, "slots": size }), pals))
}

/// The lists the page chooses from, and the Global Palbox: once for the save, not for each player.
pub fn lists(folder: &Folder) -> Value {
    let global = stored(files_of_player(folder, "")[1].as_deref(), OUTSIDE[1]).map(|(shelf, pals)| json!({ "box": shelf, "list": pals }));
    json!({ "global": global, "kinds": tables()["kinds"], "passives": tables()["passives"], "skins": tables()["skins"], "stars": STARS_MOST, "skills": tables()["skills"], "highest": HIGHEST, "most": LEVEL_MOST, "trust": TRUST })
}

// ---- Changes ----

fn put_list(pal: &mut Props, name: &str, kind: &str, start: &str, values: &[&str]) {
    pal.put(name, "ArrayProperty", Extra::One(kind.into()), Data::List(values.iter().map(|value| Data::Text(format!("{start}{value}").as_str().into())).collect()));
}

/// Names of a list of the page, each one known by the game or already on this Pal.
fn chosen<'a>(value: &'a Value, list: &str, most: usize, held: &[String]) -> Result<Vec<&'a str>> {
    let mut found: Vec<&str> = Vec::new();
    for one in crate::js::list(value).iter().map(Js::text) {
        if known(list, one).is_none() && !held.iter().any(|name| name == one) { bail!("Unknown skill {one}.") }
        if !found.contains(&one) { found.push(one) }
    }
    if found.len() > most { bail!("A Pal has {most} of these skills at most.") }
    Ok(found)
}

fn put_flag(pal: &mut Props, name: &str, value: bool) { if value || pal.get(name).is_some() { pal.put(name, "BoolProperty", Extra::None, Data::Bool(value)) } }

fn numbers_of(value: &Value, names: &[(&str, &str)], most: i64, pal: &mut Props) -> Result<()> {
    for ((name, label), value) in names.iter().zip(crate::js::list(value)) { put_byte(pal, name, clamp(value, 0, most.max(whole(pal, name)), label)?) }
    Ok(())
}

/// What the page changed on a Pal; its health follows its new numbers.
fn change(pal: &mut Props, wanted: &Value) -> Result<()> {
    // The kind first: the rest depends on it.
    let has = |name: &str| !wanted.key(name).is_null();
    if has("kind") || has("alpha") || has("lucky") {
        let kind = if has("kind") { wanted["kind"].text() } else { kind_of(pal) }.to_string();
        if has("kind") && known("kinds", &kind).is_none() { bail!("Unknown Pal {kind}.") }
        let lucky = if has("lucky") { on(&wanted["lucky"]) } else { pal.flag("IsRarePal") };
        // The game makes a lucky Pal as big as an alpha.
        // People have no alpha: the game would not know them.
        let could = known("kinds", &kind).is_some() || is_alpha(pal);
        let alpha = could && if lucky { true } else if has("alpha") { on(&wanted["alpha"]) } else { is_alpha(pal) };
        put_flag(pal, "IsRarePal", lucky);
        pal.put("CharacterID", "NameProperty", Extra::None, Data::Text(format!("{}{kind}", if alpha { ALPHA } else { "" }).as_str().into()));
    }
    for (key, value) in wanted.as_object().into_iter().flatten() {
        match key.as_str() {
            "kind" | "alpha" | "lucky" | "heal" => {}
            "nick" => {
                let nick: String = value.text().chars().filter(|one| !one.is_control()).take(NAME_MOST).collect();
                if pal.get("FilteredNickName").is_some() { pal.put("FilteredNickName", "StrProperty", Extra::None, Data::Text(nick.as_str().into())) }
                pal.put("NickName", "StrProperty", Extra::None, Data::Text(nick.as_str().into()));
            }
            "level" => { let level = clamp(value, 1, LEVEL_MOST, "Level")?; set_level(pal, level, "palExperience") }
            "gender" => { let gender = GENDERS[clamp(value, 0, 2, "Gender")? as usize]; put_enum(pal, "Gender", GENDER, &format!("{GENDER}::{gender}")) }
            "awake" => put_flag(pal, "bIsAwakening", on(value)),
            "stars" => put_byte(pal, "Rank", clamp(value, 0, STARS_MOST, "Stars")? + 1),
            // Any skin on any Pal: the game keeps who put it on.
            "skin" => {
                let skin = value.text();
                if !skin.is_empty() && known("skins", skin).is_none() && skin != pal.text("SkinName") { bail!("Unknown skin {skin}.") }
                let by = number(pal, "OwnerPlayerUId").unwrap_or_default();
                if skin.is_empty() { pal.remove("SkinName"); pal.remove("SkinAppliedCharacterId"); } else {
                    pal.put("SkinName", "NameProperty", Extra::None, Data::Text(skin.into()));
                    pal.put("SkinAppliedCharacterId", "StructProperty", Extra::Struct("Guid".into(), [0; 16]), Data::Bytes(by.to_vec()));
                }
            }
            "talents" => numbers_of(value, &TALENTS, TALENT_MOST, pal)?,
            "souls" => numbers_of(value, &SOULS, SOUL_MOST, pal)?,
            "trust" => put_int(pal, "FriendshipPoint", clamp(value, 0, TRUST.max(whole(pal, "FriendshipPoint")), "Trust")?),
            "skills" => { let list = chosen(value, "skills", SKILLS_MOST, &in_order(pal, "EquipWaza"))?; put_list(pal, "EquipWaza", "EnumProperty", SKILL, &list) }
            "learned" => { let list = chosen(value, "skills", usize::MAX, &in_order(pal, "MasteredWaza"))?; put_list(pal, "MasteredWaza", "EnumProperty", SKILL, &list) }
            "passives" => { let list = chosen(value, "passives", PASSIVES_MOST, &in_order(pal, "PassiveSkillList"))?; put_list(pal, "PassiveSkillList", "NameProperty", "", &list) }
            "work" => {
                let ranks = crate::js::list(value).iter().map(|rank| clamp(rank, 0, WORK_MOST, "Work")).collect::<Result<Vec<_>>>()?;
                let list = WORKS.iter().zip(ranks).filter(|(_, rank)| *rank > 0).map(|(work, rank)| { let mut one = Props::default(); put_enum(&mut one, "WorkSuitability", WORK, &format!("{WORK}::{work}")); put_int(&mut one, "Rank", rank); one }).collect();
                pal.put_structs("GotWorkSuitabilityAddRankList", "PalWorkSuitabilityInfo", list);
            }
            "food" => { let food = clamp(value, 0, most_food(pal), "Food")?; put_float(pal, "FullStomach", food as f32) }
            "calm" => put_float(pal, "SanityValue", clamp(value, 0, 100, "SAN")? as f32),
            _ => bail!("Unknown value {key}."),
        }
    }
    // A skill in use is one it knows.
    let (used, mut learned) = (in_order(pal, "EquipWaza"), in_order(pal, "MasteredWaza"));
    if has("skills") && !used.iter().all(|one| learned.contains(one)) {
        for one in used { if !learned.contains(&one) { learned.push(one) } }
        put_list(pal, "MasteredWaza", "EnumProperty", SKILL, &learned.iter().map(String::as_str).collect::<Vec<_>>());
    }
    let grows = ["kind", "alpha", "lucky", "awake", "level", "stars", "talents", "souls"].iter().any(|name| has(name));
    if on(wanted.key("heal")) { heal(pal) }
    if let Some(top) = top_health(pal).filter(|_| grows) { set_health(pal, top) }
    Ok(())
}

/// The box of a number, in the list of the world.
fn container<'a>(level: &'a Save, wanted: &Guid) -> Option<&'a Props> {
    let Some(Data::Map(all)) = world_of(level).ok()?.get("CharacterContainerSaveData") else { return None };
    all.iter().find(|(key, _)| key_number(key, "ID").as_ref() == Some(wanted)).and_then(|(_, one)| match one { Data::Props(one) => Some(one), _ => None })
}

fn container_mut<'a>(level: &'a mut Save, wanted: &Guid) -> Option<&'a mut Props> {
    let Some(Data::Map(all)) = world_mut(level).ok()?.get_mut("CharacterContainerSaveData") else { return None };
    all.iter_mut().find(|(key, _)| key_number(key, "ID").as_ref() == Some(wanted)).and_then(|(_, one)| match one { Data::Props(one) => Some(one), _ => None })
}

/// In the slot of a box: the player (16), then the Pal.
const WHO: usize = 16;

fn holds(slot: &Data, id: &Guid) -> bool { matches!(slot, Data::Props(slot) if raw(slot).is_some_and(|raw| raw.at::<16>(WHO).ok().as_ref() == Some(id))) }

/// The Pals a guild knows: its number (16), its name, how many, then a player and a Pal for each.
pub fn members(raw: &[u8]) -> Option<(usize, usize)> {
    let size = raw.i32(16).ok()?;
    let at = 20 + if size < 0 { size.unsigned_abs() as usize * 2 } else { size as usize };
    let count = raw.u32(at).ok()? as usize;
    (raw.len() >= at + 4 + count * 32).then_some((at, count))
}

/// Tells the guild of a Pal about its copy, or that the Pal is gone.
fn tell_guild(level: &mut Save, id: &Guid, copy: Option<&Guid>) -> Result<()> {
    let Some(Data::Map(groups)) = world_mut(level)?.get_mut("GroupSaveDataMap") else { return Ok(()) };
    for (_, group) in groups {
        let Data::Props(group) = group else { continue };
        let Some(old) = raw(group) else { continue };
        let Some((at, count)) = members(old) else { continue };
        let Some(found) = (0..count).map(|one| at + 4 + one * 32).find(|place| old.at::<16>(place + 16).ok().as_ref() == Some(id)) else { continue };
        let mut new = old.to_vec();
        match copy {
            Some(copy) => {
                let mut line = new[found..found + 32].to_vec();
                line[16..].copy_from_slice(copy);
                let end = at + 4 + count * 32;
                new.splice(end..end, line);
                new.set(at, &(count as u32 + 1).to_le_bytes())?;
            }
            None => { new.drain(found..found + 32); new.set(at, &(count as u32 - 1).to_le_bytes())? }
        }
        return set_raw(group, new);
    }
    Ok(())
}

fn find(level: &Save, id: &Guid) -> Result<usize> {
    people(level)?.iter().position(|(key, _)| key_number(key, "InstanceId").as_ref() == Some(id)).ok_or_else(|| Error::new("This Pal is no longer in the save."))
}

/// A Pal of the world once more, in the Palbox.
fn copy_in_world(level: &mut Save, palbox: Option<Guid>, source: &Props) -> Result<()> {
    let palbox = palbox.ok_or_else(odd)?;
    let shelf = container(level, &palbox).ok_or_else(odd)?;
    let used: HashSet<i64> = shelf.structs("Slots").map(|slot| whole(slot, "SlotIndex")).collect();
    let Some(free) = (0..whole(shelf, "SlotNum")).find(|slot| !used.contains(slot)) else { bail!("The Palbox is full: release a Pal first.") };
    // A Pal of the same Palbox is the model of what is around the new one.
    let Some(Data::Props(like)) = container_mut(level, &palbox).and_then(|shelf| shelf.list_mut("Slots")).and_then(|slots| slots.first().cloned()) else { bail!("Put one Pal in the Palbox first: it is the model of the new ones.") };
    let model: Guid = raw(&like).and_then(|raw| raw.at(WHO).ok()).ok_or_else(odd)?;
    let new = files::random::<16>();
    let (key, value) = &people(level)?[find(level, &model)?];
    let (mut key, mut value, mut someone) = (key.clone(), value.clone(), Someone::read(value).ok_or_else(odd)?);
    let model_values = someone.values()?.clone();
    let values = someone.values_mut()?;
    *values = source.clone();
    for name in ["OwnerPlayerUId", "OldOwnerPlayerUIds", "LastNickNameModifierPlayerUid"] { if let Some(prop) = model_values.0.iter().find(|prop| prop.name.value == name) { values.0.retain(|prop| prop.name.value != name); values.0.push(prop.clone()) } }
    // Things that belong to the first one alone.
    for name in ["ItemContainerId", "EquipItemContainerId", "MapObjectConcreteInstanceIdAssignedToExpedition"] { values.remove(name); }
    let slot_name = if model_values.get("SlotID").is_some() { "SlotID" } else { "SlotId" };
    let mut slot = model_values.0.iter().find(|prop| prop.name.value == slot_name).cloned().ok_or_else(odd)?;
    let Data::Props(place) = &mut slot.data else { return Err(odd()) };
    put_int(place, "SlotIndex", free);
    values.0.retain(|prop| !prop.name.value.eq_ignore_ascii_case("SlotId"));
    values.0.push(slot);
    someone.write(&mut value)?;
    let Data::Props(names) = &mut key else { return Err(odd()) };
    if let Some(Data::Bytes(id)) = names.get_mut("InstanceId") { *id = new.to_vec() }
    people_mut(level)?.push((key, value));
    let mut slot = like;
    put_int(&mut slot, "SlotIndex", free);
    let mut line = raw(&slot).ok_or_else(odd)?.to_vec();
    line.set(WHO, &new)?;
    set_raw(&mut slot, line)?;
    container_mut(level, &palbox).and_then(|shelf| shelf.list_mut("Slots")).ok_or_else(odd)?.push(Data::Props(slot));
    tell_guild(level, &model, Some(&new))
}

/// The same in a storage with its own file, whose empty places are all there.
fn copy_outside(file: &mut Save, uid: Guid, source: &Props) -> Result<()> {
    let Some(slot) = file.props.structs_mut("SaveParameterArray").find(|slot| slot.props("SaveParameter").is_none_or(|pal| !is_there(pal))) else { bail!("This storage is full: release a Pal first.") };
    let empty = slot.props("SaveParameter").ok_or_else(odd)?.clone();
    let pal = slot.props_mut("SaveParameter").ok_or_else(odd)?;
    // What this Pal does not say is as in an empty place, except where it is kept.
    for prop in &source.0 {
        if ["SlotId", "SlotID", "ItemContainerId", "EquipItemContainerId"].contains(&prop.name.value.as_str()) { continue }
        pal.0.retain(|one| one.name.value != prop.name.value);
        pal.0.push(prop.clone());
    }
    if let Some(place) = empty.props("SlotId").or_else(|| empty.props("SlotID")) {
        let mut place = place.clone();
        put_int(&mut place, "SlotIndex", 0);
        for name in ["SlotId", "SlotID"] { if let Some(held) = pal.props_mut(name) { *held = place.clone() } }
    }
    pal.put("OwnerPlayerUId", "StructProperty", Extra::Struct("Guid".into(), [0; 16]), Data::Bytes(uid.to_vec()));
    if let Some(Data::Bytes(id)) = slot.props_mut("InstanceId").and_then(|id| id.get_mut("InstanceId")) { *id = files::random::<16>().to_vec() }
    Ok(())
}

fn release_in_world(level: &mut Save, id: &Guid) -> Result<()> {
    let at = find(level, id)?;
    people_mut(level)?.remove(at);
    if let Some(Data::Map(all)) = world_mut(level)?.get_mut("CharacterContainerSaveData") {
        for (_, shelf) in all {
            let slots = match shelf { Data::Props(shelf) => shelf.list_mut("Slots"), _ => None };
            if let Some(slots) = slots { slots.retain(|slot| !holds(slot, id)) }
        }
    }
    tell_guild(level, id, None)
}

/// Where the changes of a player go: the world, and the two storages when they change.
pub struct Files { pub world: Save, outside: [Option<(PathBuf, Save, bool)>; 2] }

impl Files {
    pub fn open(folder: &Folder, name: &str, world: Save) -> Self {
        Self { world, outside: files_of_player(folder, name).map(|file| file.and_then(|file| open(&file).ok().map(|save| (file, save, false)))) }
    }

    pub fn into_changed(self) -> (Save, Vec<(PathBuf, Vec<u8>)>) {
        (self.world, self.outside.into_iter().flatten().filter(|(.., changed)| *changed).map(|(file, save, _)| (file, save.write())).collect())
    }

    /// The file of a Pal, its slot there; none for a Pal of the world.
    fn slot(&mut self, id: &str) -> Result<Option<&mut Props>> {
        let gone = || Error::new("This Pal is no longer in the save.");
        let Some(at) = OUTSIDE.iter().position(|one| id.starts_with(one.2)) else { return Ok(None) };
        let place: usize = id[1..].parse().map_err(|_| gone())?;
        let (_, save, changed) = self.outside[at].as_mut().ok_or_else(gone)?;
        *changed = true;
        save.props.structs_mut("SaveParameterArray").nth(place).ok_or_else(gone).map(Some)
    }

    /// Changes one Pal, and gives it back.
    fn with(&mut self, id: &str, change: impl FnOnce(&mut Props) -> Result<()>) -> Result<Props> {
        if let Some(slot) = self.slot(id)? {
            let pal = slot.props_mut("SaveParameter").ok_or_else(odd)?;
            change(pal)?;
            return Ok(pal.clone());
        }
        let id = guid(id)?;
        let at = find(&self.world, &id)?;
        let value = &mut people_mut(&mut self.world)?[at].1;
        let mut someone = Someone::read(value).ok_or_else(odd)?;
        change(someone.values_mut()?)?;
        someone.write(value)?;
        Ok(someone.values()?.clone())
    }
}

/// "w" and 32 characters.
fn guid(id: &str) -> Result<Guid> {
    id.strip_prefix(WORLD).and_then(|id| hex::decode(id).ok()).and_then(|id| id.try_into().ok()).ok_or_else(|| Error::new(format!("Unknown Pal {id}.")))
}

/// `creatures`: {Pal: what changes}, `copies`: [{from, to, count, changes}], `release`: [Pal]
pub fn apply(files: &mut Files, player: &Save, uid: Guid, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let label = |pal: &Props| if pal.text("NickName").is_empty() { called(pal) } else { pal.text("NickName").to_string() };
    let mut lines = Vec::new();
    for (id, wanted) in each(changes, "creatures") {
        let pal = files.with(id, |pal| change(pal, wanted))?;
        lines.push(format!("{} changed", label(&pal)));
    }
    counted(done, "Pals", lines);
    let palbox = Boxes::of(player)?.storage;
    let mut lines = Vec::new();
    for one in list(changes, "copies") {
        let mut source = match one.key("from").text().strip_prefix(PACKED) { Some(text) => unpacked(text)?, None => files.with(one.key("from").text(), |_| Ok(()))? };
        if one.key("changes").is_object() { change(&mut source, &one["changes"])? }
        let count = clamp_or(one.key("count"), 1, 1, COPIES as i64, "Copies")?;
        for _ in 0..count {
            match OUTSIDE.iter().position(|place| one.key("to") == place.0) {
                Some(at) => {
                    let Some((_, save, changed)) = files.outside[at].as_mut() else { bail!("{} is not in this save.", OUTSIDE[at].1) };
                    copy_outside(save, uid, &source)?;
                    *changed = true;
                }
                None => copy_in_world(&mut files.world, palbox, &source)?,
            }
        }
        lines.push(format!("{} x{count} added", label(&source)));
    }
    counted(done, "New Pals", lines);
    let mut lines = Vec::new();
    for id in list(changes, "release").iter().map(Js::text) {
        let pal = files.with(id, |_| Ok(()))?;
        lines.push(format!("{} released", label(&pal)));
        match files.slot(id)? {
            Some(slot) => {
                let pal = slot.props_mut("SaveParameter").ok_or_else(odd)?;
                clear(pal);
            }
            None => release_in_world(&mut files.world, &guid(id)?)?,
        }
    }
    counted(done, "Pals released", lines);
    Ok(())
}

/// An empty place of a storage, as the game leaves it.
fn clear(pal: &mut Props) {
    for name in ["Exp", "Level", "Rank", "MasteredWaza", "GotWorkSuitabilityAddRankList", "IsRarePal", "bIsAwakening"].into_iter().chain(SOULS.iter().map(|one| one.0)) { pal.remove(name); }
    for (name, _) in TALENTS { put_byte(pal, name, 0) }
    put_int(pal, "FriendshipPoint", 0);
    put_list(pal, "EquipWaza", "EnumProperty", SKILL, &[]);
    put_names(pal, "PassiveSkillList", &[]);
    for name in ["NickName", "FilteredNickName"] { pal.put(name, "StrProperty", Extra::None, Data::Text("".into())) }
    pal.put("CharacterID", "NameProperty", Extra::None, Data::Text("None".into()));
    pal.put("OwnerPlayerUId", "StructProperty", Extra::Struct("Guid".into(), [0; 16]), Data::Bytes(vec![0; 16]));
    set_health(pal, 0);
    for name in ["SlotId", "SlotID"] { if let Some(place) = pal.props_mut(name) { put_int(place, "SlotIndex", -1) } }
}
