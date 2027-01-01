//! Where a base is, and a base once more in another world. What belongs to a base is the one that
//! PalworldSaveTools (deafdudecomputers, MIT) exports; what each part holds comes from there too.
use super::*;

/// The worlds lie in the same map: two bases closer than this touch each other.
const APART: f64 = 7_000.0;
pub const FARTHEST: i64 = 2_000_000;
/// In what was built: its base, its guild, where it is, its repair, who built it.
const BASE: usize = 32;
const THERE: usize = 104;
const REPAIR: usize = 152;
const BUILDER: usize = 200;
/// Where the Pals of the base come out, and the number of their box.
const DOOR: usize = 48;
const WORKERS: usize = 98;
const NOBODY: Guid = [0; 16];
/// The Pal Box, without which a base is nothing.
const HEART: &str = "PalBoxV2";

/// The record of a base: where it is in it, then its guild and its Pal Box.
struct Camp { at: usize, guild: usize, heart: usize }

fn camp(raw: &[u8]) -> Result<Camp> {
    let size = raw.i32(16)?;
    let at = 21 + if size < 0 { size.unsigned_abs() as usize * 2 } else { size as usize } + 32;
    if raw.len() < at + 164 { return Err(odd()) }
    Ok(Camp { at, guild: at + 52, heart: at + 148 })
}

fn read(raw: &[u8], at: usize) -> Result<[f64; 3]> { Ok([raw.u64(at)?, raw.u64(at + 8)?, raw.u64(at + 16)?].map(f64::from_bits)) }

/// Moves the place written there.
fn shift(props: &mut Props, at: usize, by: [f64; 3]) -> Result<()> {
    let mut data = raw(props).ok_or_else(odd)?.to_vec();
    for (axis, (now, more)) in read(&data, at)?.into_iter().zip(by).enumerate() { data.set(at + axis * 8, &(now + more).to_le_bytes())? }
    set_raw(props, data)
}

fn entry<'a>(level: &'a Save, id: &Guid) -> Option<(&'a Data, &'a Props)> {
    let Some(Data::Map(bases)) = world_of(level).ok()?.get("BaseCampSaveData") else { return None };
    bases.iter().find_map(|(key, base)| match (key, base) { (Data::Bytes(number), Data::Props(base)) if number.at::<16>(0).ok().as_ref() == Some(id) => Some((key, base)), _ => None })
}

/// Where a base is: two sides, then the height.
pub fn place(level: &Save, id: &Guid) -> Option<[f64; 3]> {
    let record = raw(entry(level, id)?.1)?;
    read(record, camp(record).ok()?.at).ok()
}

/// What was built there. The Pal Box belongs to the base that names it.
fn is_of(thing: &Props, id: &Guid, heart: &Guid) -> bool {
    let Some(model) = thing.props("Model").and_then(raw) else { return false };
    if thing.text("MapObjectId") == HEART { return model.at::<16>(0).ok().as_ref() == Some(heart) }
    model.at::<16>(BASE).ok().as_ref() == Some(id)
}

pub fn move_to(level: &mut Save, id: &Guid, to: [f64; 3]) -> Result<()> {
    let record = entry(level, id).and_then(|one| raw(one.1)).ok_or_else(odd)?;
    let (at, heart) = { let camp = camp(record)?; (camp.at, record.at::<16>(camp.heart)?) };
    let now = read(record, at)?;
    let by = [to[0] - now[0], to[1] - now[1], to[2] - now[2]];
    let world = world_mut(level)?;
    let Some(Data::Map(bases)) = world.get_mut("BaseCampSaveData") else { return Err(odd()) };
    for (key, base) in bases {
        let (Data::Bytes(number), Data::Props(base)) = (key, base) else { continue };
        if number.at::<16>(0).ok().as_ref() != Some(id) { continue }
        shift(base, at, by)?;
        shift(base.props_mut("WorkerDirector").ok_or_else(odd)?, DOOR, by)?;
    }
    for thing in world.structs_mut("MapObjectSaveData") { if is_of(thing, id, &heart) { shift(thing.props_mut("Model").ok_or_else(odd)?, THERE, by)? } }
    Ok(())
}

// ---- A base once more ----

/// Every number that changes, wherever it is written.
fn renew(data: &mut Data, new: &HashMap<Guid, Guid>) {
    match data {
        Data::Bytes(raw) | Data::Raw(raw) => {
            let mut at = 0;
            while at + 16 <= raw.len() {
                match <&Guid>::try_from(&raw[at..at + 16]).ok().and_then(|old| new.get(old)) { Some(number) => { raw[at..at + 16].copy_from_slice(number); at += 16 } None => at += 1 }
            }
        }
        Data::List(all) | Data::Structs(_, all) => all.iter_mut().for_each(|one| renew(one, new)),
        Data::Map(all) => all.iter_mut().for_each(|(key, value)| { renew(key, new); renew(value, new) }),
        Data::Props(props) => props.0.iter_mut().for_each(|prop| renew(&mut prop.data, new)),
        _ => {}
    }
}

fn fresh(new: &mut HashMap<Guid, Guid>, old: Guid) { if old != NOBODY { new.entry(old).or_insert_with(files::random::<16>); } }

fn modules(thing: &Props) -> impl Iterator<Item = (&str, &[u8])> {
    let list = match thing.props("ConcreteModel").and_then(|model| model.get("ModuleMap")) { Some(Data::Map(list)) => list.as_slice(), _ => &[] };
    list.iter().filter_map(|(key, module)| match (key, module) { (Data::Text(key), Data::Props(module)) => Some((key.value.rsplit("::").next()?, raw(module)?)), _ => None })
}

fn boxes<'a>(level: &'a Save, list: &str, wanted: &HashSet<Guid>) -> Result<Vec<&'a (Data, Data)>> {
    let Some(Data::Map(all)) = world_of(level)?.get(list) else { return Err(odd()) };
    Ok(all.iter().filter(|(key, _)| key_number(key, "ID").is_some_and(|id| wanted.contains(&id))).collect())
}

/// The guild of a player: its number, and where its bases and its Pal Boxes are listed.
fn guild(level: &Save, player: &Guid) -> Result<Guid> {
    let Some(Data::Map(groups)) = world_of(level)?.get("GroupSaveDataMap") else { return Err(odd()) };
    groups.iter().filter_map(|(_, group)| match group { Data::Props(group) if group.text("GroupType").ends_with("::Guild") => raw(group), _ => None })
        .find(|record| record.windows(16).any(|part| part == player)).and_then(|record| record.at(0).ok())
        .ok_or_else(|| Error::new("The player of that world has no guild yet: place a Pal Box there first."))
}

/// Tells a guild about its new base.
fn tell(level: &mut Save, wanted: &Guid, base: &Guid, heart: &Guid) -> Result<()> {
    let Some(Data::Map(groups)) = world_mut(level)?.get_mut("GroupSaveDataMap") else { return Err(odd()) };
    for (_, group) in groups {
        let Data::Props(group) = group else { continue };
        let Some(old) = raw(group).filter(|old| old.at::<16>(0).ok().as_ref() == Some(wanted)) else { continue };
        let mut new = old.to_vec();
        // Its Pals, then five bytes, then the bases, two numbers, and the Pal Boxes.
        let (at, count) = super::pals::members(old).ok_or_else(odd)?;
        let bases = at + 4 + count * 32 + 5;
        let size = new.u32(bases)? as usize;
        let hearts = bases + 4 + size * 16 + 8;
        let many = new.u32(hearts)? as usize;
        if size > 128 || many > 128 || new.len() < hearts + 4 + many * 16 { return Err(odd()) }
        new.splice(hearts + 4 + many * 16..hearts + 4 + many * 16, *heart);
        new.set(hearts, &(many as u32 + 1).to_le_bytes())?;
        new.splice(bases + 4 + size * 16..bases + 4 + size * 16, *base);
        new.set(bases, &(size as u32 + 1).to_le_bytes())?;
        return set_raw(group, new);
    }
    Err(odd())
}

/// Left in the first world: what is sold there, and the eggs, which are Pals of their own.
fn stays(thing: &Props) -> bool {
    let kind = thing.text("MapObjectId");
    ["ItemBooth", "PalBooth"].contains(&kind) || kind.starts_with("PalEgg") && !kind.contains("Hatching") && !kind.contains("Incubator")
}

/// A list of the world. The game leaves it out while it is empty: it is made like the one of the other world.
fn like<'a>(world: &'a mut Props, source: &Props, list: &str) -> Result<&'a mut Data> {
    if world.get(list).is_none() {
        let mut prop = source.0.iter().find(|prop| prop.name.value == list).ok_or_else(odd)?.clone();
        match &mut prop.data { Data::Map(all) => all.clear(), Data::Structs(_, all) | Data::List(all) => all.clear(), _ => return Err(odd()) }
        world.0.push(prop);
    }
    world.get_mut(list).ok_or_else(odd)
}

/// Builds a base again in another world, at the same place, with what its chests hold. Its Pals stay
/// in the first world. Answers how many things were built.
pub fn copy(from: &Save, id: &Guid, to: &mut Save, player: &Guid) -> Result<usize> {
    let (key, base) = entry(from, id).ok_or_else(odd)?;
    let record = raw(base).ok_or_else(odd)?;
    let at = camp(record)?;
    let (here, old_guild, old_heart) = (read(record, at.at)?, record.at::<16>(at.guild)?, record.at::<16>(at.heart)?);
    for other in super::storage::bases(to) {
        let Some(there) = place(to, &other) else { continue };
        let far = here.iter().zip(there).map(|(one, two)| (one - two).powi(2)).sum::<f64>().sqrt();
        if far < APART { bail!("A base of that world is already there ({:.0} m away). Move one of the two first.", far / 100.0) }
    }
    let world = world_of(from)?;
    let things: Vec<&Props> = world.structs("MapObjectSaveData").filter(|thing| is_of(thing, id, &old_heart) && !stays(thing)).collect();
    if !things.iter().any(|thing| thing.text("MapObjectId") == HEART) { bail!("This base has no Pal Box: the other world would not know it.") }

    // A number of its own for each thing, each work, each chest and each worn object.
    let mut new = HashMap::new();
    let new_guild = guild(to, player)?;
    fresh(&mut new, *id);
    let (mut bags, mut pens) = (HashSet::new(), HashSet::new());
    for thing in &things {
        let model = thing.props("Model").and_then(raw).ok_or_else(odd)?;
        fresh(&mut new, model.at(0)?);
        fresh(&mut new, model.at(16)?);
        for (kind, data) in modules(thing) {
            let list = match kind { "ItemContainer" => &mut bags, "CharacterContainer" => &mut pens, _ => continue };
            if let Ok(number) = data.at::<16>(0) { if number != NOBODY { list.insert(number); } }
        }
    }
    pens.insert(base.props("WorkerDirector").and_then(raw).ok_or_else(odd)?.at(WORKERS)?);
    bags.iter().chain(&pens).for_each(|number| fresh(&mut new, *number));
    let works: Vec<&Props> = world.structs("WorkSaveData").filter(|work| raw(work).is_some_and(|data| data.windows(16).any(|part| part == id))).collect();
    let known: HashSet<Guid> = works.iter().filter_map(|work| raw(work)?.at(0).ok()).collect();
    known.iter().for_each(|number| fresh(&mut new, *number));
    let mut new_bags = boxes(from, "ItemContainerSaveData", &bags)?.into_iter().cloned().collect::<Vec<_>>();
    let mut worn = HashSet::new();
    for (_, bag) in &mut new_bags {
        let Data::Props(bag) = bag else { continue };
        let Some(slots) = bag.list_mut("Slots") else { continue };
        slots.retain(|slot| {
            let Some(slot) = (match slot { Data::Props(slot) => raw(slot).and_then(Slot::read), _ => None }) else { return true };
            if slot.name.starts_with("PalEgg_") { return false }
            if slot.record() != NOBODY { worn.insert(slot.record()); }
            true
        });
    }
    let new_records: Vec<Data> = world.structs("DynamicItemSaveData").filter(|one| raw(one).and_then(record_number).is_some_and(|number| worn.contains(&number))).map(|one| Data::Props(one.clone())).collect();
    worn.iter().for_each(|number| fresh(&mut new, *number));
    new.insert(old_guild, new_guild);

    let new_things = things.into_iter().map(|thing| {
        let mut thing = thing.clone();
        let model = thing.props_mut("Model").ok_or_else(odd)?;
        let mut data = raw(model).ok_or_else(odd)?.to_vec();
        data.set(BASE, id)?;
        if !known.contains(&data.at::<16>(REPAIR)?) { data.set(REPAIR, &NOBODY)? }
        data.set(BUILDER, player)?;
        set_raw(model, data)?;
        if let Some(Data::Map(list)) = thing.props_mut("ConcreteModel").and_then(|model| model.get_mut("ModuleMap")) {
            for (key, module) in list {
                let (Data::Text(key), Data::Props(module)) = (key, module) else { continue };
                // Somebody at work on a thing that does not come along.
                if key.value.ends_with("::Workee") && raw(module).and_then(|data| data.at::<16>(0).ok()).is_some_and(|work| !known.contains(&work)) {
                    let mut data = raw(module).ok_or_else(odd)?.to_vec();
                    data.set(0, &NOBODY)?;
                    set_raw(module, data)?;
                }
            }
        }
        Ok(Data::Props(thing))
    }).collect::<Result<Vec<_>>>()?;
    let new_works: Vec<Data> = works.into_iter().map(|work| {
        let mut work = work.clone();
        if let Some(Data::Map(people)) = work.get_mut("WorkAssignMap") { people.clear() }
        Data::Props(work)
    }).collect();
    let new_pens: Vec<(Data, Data)> = boxes(from, "CharacterContainerSaveData", &pens)?.into_iter().cloned().map(|(key, mut pen)| {
        if let Data::Props(pen) = &mut pen { if let Some(slots) = pen.list_mut("Slots") { slots.clear() } }
        (key, pen)
    }).collect();
    let (mut key, mut base) = (key.clone(), base.clone());
    if let Some(work) = base.props_mut("WorkCollection") {
        let data = raw(work).ok_or_else(odd)?.to_vec();
        let count = data.u32(16)? as usize;
        let end = 20 + count * 16;
        let left: Vec<u8> = data.get(20..end).ok_or_else(odd)?.as_chunks::<16>().0.iter().filter(|work| known.contains(*work)).flatten().copied().collect();
        set_raw(work, [&data[..16], &((left.len() / 16) as u32).to_le_bytes(), &left, &data[end..]].concat())?;
    }
    renew(&mut key, &new);
    let mut base = Data::Props(std::mem::take(&mut base));
    renew(&mut base, &new);

    let built = new_things.len();
    let source = world_of(from)?;
    let world = world_mut(to)?;
    for (list, entries) in [("BaseCampSaveData", vec![(key, base)]), ("ItemContainerSaveData", new_bags), ("CharacterContainerSaveData", new_pens)] {
        let Data::Map(all) = like(world, source, list)? else { return Err(odd()) };
        for (mut key, mut value) in entries { if list != "BaseCampSaveData" { renew(&mut key, &new); renew(&mut value, &new) } all.push((key, value)) }
    }
    for (list, entries) in [("MapObjectSaveData", new_things), ("WorkSaveData", new_works), ("DynamicItemSaveData", new_records)] {
        if entries.is_empty() { continue }
        let (Data::Structs(_, all) | Data::List(all)) = like(world, source, list)? else { return Err(odd()) };
        for mut one in entries { renew(&mut one, &new); all.push(one) }
    }
    tell(to, &new_guild, &new[id], &new[&old_heart])?;
    Ok(built)
}

fn record_number(raw: &[u8]) -> Option<Guid> { super::record(raw).map(|one| one.0) }

#[cfg(test)]
mod tests {
    use super::super::super::gvas::made;
    use super::*;

    const ME: Guid = [1; 16];
    const GUILD: Guid = [4; 16];

    fn data(raw: Vec<u8>) -> Props { made::props(&[made::bytes("RawData", raw)]) }

    fn spot(x: f64) -> Vec<u8> { [0.0, 0.0, 0.0, 1.0, x, 20.0, 30.0, 1.0, 1.0, 1.0].iter().flat_map(|one: &f64| one.to_le_bytes()).collect() }

    fn world(lists: &[super::super::super::gvas::Prop]) -> Save {
        let guild = [&GUILD[..], &text("Us"), &0u32.to_le_bytes(), &[9; 5], &0u32.to_le_bytes(), &[0; 8], &0u32.to_le_bytes(), &text("Name"), &ME].concat();
        let guild = made::props(&[made::text("GroupType", "EPalGroupType::Guild"), made::bytes("RawData", guild)]);
        let all = [&[made::any_map("GroupSaveDataMap", vec![(Data::Bytes(GUILD.to_vec()), Data::Props(guild))])], lists].concat();
        Save::read(&made::save(&made::props(&[made::object("worldSaveData", "PalWorldSaveData", made::props(&all))]))).unwrap()
    }

    fn full() -> Save {
        let named = |number: u8| made::props(&[made::value("ID", "Guid", vec![number; 16])]);
        let camp = [&[40; 16][..], &text("Home"), &[1], &spot(10.0), &3500f32.to_le_bytes(), &GUILD, &spot(0.0), &[50; 16], &[0; 4]].concat();
        let base = [made::bytes("RawData", camp), made::object("WorkerDirector", "Any", data([&[40; 16][..], &spot(11.0), &[0; 2], &[60; 16]].concat())), made::object("WorkCollection", "Any", data([&[40; 16][..], &2u32.to_le_bytes(), &[70; 16], &[71; 16], &[0; 4]].concat()))];
        let thing = |kind: &str, number: u8, modules: Vec<(Data, Data)>| {
            let model = [&[number; 16][..], &[number + 1; 16], &[40; 16], &GUILD, &[0; 8], &spot(f64::from(number)), &[70; 16], &[0; 32], &[8; 16]].concat();
            made::props(&[made::text("MapObjectId", kind), made::object("Model", "Any", data(model)), made::object("ConcreteModel", "Any", made::props(&[made::any_map("ModuleMap", modules)]))])
        };
        let module = |kind: &str, number: u8| (Data::Text(format!("EPalMapObjectConcreteModelModuleType::{kind}").as_str().into()), Data::Props(data(vec![number; 16])));
        let slot = Slot { place: 0, count: 1, name: "Head001".into(), rest: [vec![0; 16], vec![80; 16]].concat() }.write();
        world(&[made::any_map("BaseCampSaveData", vec![(Data::Bytes(vec![40; 16]), Data::Props(made::props(&base)))]),
            made::list("MapObjectSaveData", "Any", vec![thing(HEART, 50, vec![]), thing("ItemChest", 52, vec![module("ItemContainer", 62), module("Workee", 72)]), thing("PalEgg", 54, vec![])]),
            made::list("WorkSaveData", "Any", vec![data([[70; 16], [40; 16]].concat())]),
            made::map("ItemContainerSaveData", vec![(named(62), made::props(&[made::list("Slots", "Any", vec![data(slot)])]))]),
            made::map("CharacterContainerSaveData", vec![(named(60), made::props(&[made::list("Slots", "Any", vec![data(vec![5; 32])])]))]),
            made::list("DynamicItemSaveData", "Any", vec![data([vec![0; 16], vec![80; 16], text("Head001")].concat())])])
    }

    #[test]
    fn a_base_moves_and_is_built_again_in_an_empty_world() {
        let mut home = full();
        let id = [40; 16];
        move_to(&mut home, &id, [110.0, 20.0, 530.0]).unwrap();
        assert_eq!(place(&home, &id), Some([110.0, 20.0, 530.0]));
        let chest = world_of(&home).unwrap().structs("MapObjectSaveData").nth(1).unwrap().clone();
        assert_eq!(read(raw(chest.props("Model").unwrap()).unwrap(), THERE).unwrap(), [152.0, 20.0, 530.0]);

        let mut other = world(&[]);
        assert_eq!(copy(&home, &id, &mut other, &ME).unwrap(), 2, "the egg stays");
        let other = Save::read(&other.write()).unwrap();
        let new = super::super::storage::bases(&other);
        assert_eq!((new.len(), place(&other, &new[0])), (1, Some([110.0, 20.0, 530.0])));
        let all = world_of(&other).unwrap();
        // Everything has a number of its own, and the numbers still go together.
        let written = other.write();
        for number in [40, 50, 51, 52, 53, 60, 62, 70, 71, 72, 80] { assert!(!written.windows(16).any(|part| part == [number; 16]), "{number}"); }
        let chest = all.structs("MapObjectSaveData").nth(1).unwrap();
        let bag: Guid = modules(chest).next().unwrap().1.at(0).unwrap();
        assert_eq!(bag_places(&other).unwrap().get(&bag), Some(&0));
        assert_eq!(raw(all.structs("WorkSaveData").next().unwrap()).unwrap().at::<16>(0), raw(chest.props("Model").unwrap()).unwrap().at::<16>(REPAIR));
        // The guild knows its base and its Pal Box.
        let Some(Data::Map(groups)) = all.get("GroupSaveDataMap") else { panic!() };
        let Data::Props(guild) = &groups[0].1 else { panic!() };
        assert!(raw(guild).unwrap().windows(16).any(|part| part == new[0]));
        let mut other = other;
        assert!(copy(&home, &id, &mut other, &ME).unwrap_err().message.contains("already there"));
    }
}
