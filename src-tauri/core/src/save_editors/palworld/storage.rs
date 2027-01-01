//! The chests of the bases and the one of the guild: each base is a page of its own.
use super::*;

/// (name in the save, name in the game, whether new things can go in)
const CHESTS: [(&str, &str, bool); 32] = [
    ("ItemChest", "Wooden Chest", true), ("ItemChest_02", "Metal Chest", true), ("ItemChest_03", "Refined Metal Chest", true), ("ItemChest_04", "Advanced Chest", true),
    ("Box_Wood", "Wooden Box", true), ("Box01_Iron", "Small Container", true), ("Box02_Iron", "Cloth Covered Container", true), ("Container01_Iron", "Large Container", true),
    ("Barrel_Wood", "Wooden Barrel", true), ("Barrel01_Iron", "Red Metal Barrel", true), ("Barrel02_Iron", "Blue Metal Barrel", true), ("Barrel03_Iron", "Green Metal Barrel", true),
    ("Shelf_Wood", "Wooden Shelf", true), ("Shelf01_Iron", "Iron Shelf", true), ("Shelf02_Iron", "Long Iron Shelf", true), ("Shelf03_Iron", "Orange Locker", true), ("Shelf04_Iron", "Locker", true),
    ("Shelf_Cask_Wood", "Wooden Barrel Shelf", true), ("Shelf_Hang01_Wood", "Wooden Wall Shelf", true), ("Shelf_Hang02_Wood", "Wooden Decorative Wall Shelf", true), ("Shelf01_Wall_Iron", "Iron Wall Shelf", true),
    ("Box01_Stone", "Antique Braided Basket", true), ("Shelf02_Stone", "Antique Wardrobe", true), ("Shelf03_Stone", "Antique Chest", true), ("Shelf04_Stone", "Antique Side Chest", true), ("Shelf05_Stone", "Antique Cabinet", true), ("Shelf06_Stone", "Antique Long Cabinet", true),
    ("CoolerBox", "Cooler Box", false), ("Refrigerator", "Refrigerator", false), ("PalFoodBox", "Feed Box", false), ("CoolerPalFoodBox", "Cold Food Box", false), ("PalMedicineBox", "Medicine Rack", false),
];

const GUILD: &str = "guild";
/// Where a thing that was placed says which base it belongs to, after its own two numbers.
const BASE: usize = 32;

pub struct Storage { pub id: String, pub name: String, pub kept: Vec<Kept> }

/// The bases of the world, in the order of the save.
pub fn bases(level: &Save) -> Vec<Guid> {
    let Some(Data::Map(bases)) = world_of(level).ok().and_then(|world| world.get("BaseCampSaveData")) else { return Vec::new() };
    bases.iter().filter_map(|(key, _)| match key { Data::Bytes(raw) => raw.at(0).ok(), _ => None }).collect()
}

/// The chest the guild shares.
fn of_guild(level: &Save) -> Option<Guid> {
    let Some(Data::Map(guilds)) = world_of(level).ok()?.get("GuildExtraSaveDataMap") else { return None };
    guilds.iter().find_map(|(_, guild)| match guild { Data::Props(guild) => raw(guild.props("GuildItemStorage")?)?.at(0).ok(), _ => None })
}

pub fn storages(level: &Save) -> Result<Vec<Storage>> {
    let places = bag_places(level)?;
    let mut found: Vec<Storage> = bases(level).iter().enumerate().map(|(at, id)| Storage { id: hex::encode(id), name: format!("Base {}", at + 1), kept: Vec::new() }).collect();
    let mut counts: HashMap<(String, &str), usize> = HashMap::new();
    for thing in world_of(level)?.structs("MapObjectSaveData") {
        let Some((_, name, takes)) = CHESTS.iter().find(|chest| chest.0 == thing.text("MapObjectId")) else { continue };
        let base: Option<Guid> = thing.props("Model").and_then(raw).and_then(|raw| raw.at(BASE).ok());
        let Some(storage) = base.and_then(|base| found.iter_mut().find(|one| one.id == hex::encode(base))) else { continue };
        let Some(Data::Map(modules)) = thing.props("ConcreteModel").and_then(|model| model.get("ModuleMap")) else { continue };
        let bag = modules.iter().find_map(|(key, module)| match (key, module) { (Data::Text(key), Data::Props(module)) if key.value.ends_with("::ItemContainer") => raw(module)?.at(0).ok(), _ => None });
        let Some(place) = bag.and_then(|bag: Guid| places.get(&bag)) else { continue };
        let count = counts.entry((storage.id.clone(), name)).or_default();
        *count += 1;
        storage.kept.push(Kept { place: Some(*place), label: format!("{name} {count}"), takes: *takes, keys: false });
    }
    if let Some(place) = of_guild(level).and_then(|bag| places.get(&bag)) {
        found.push(Storage { id: GUILD.into(), name: "Guild chest".into(), kept: vec![Kept { place: Some(*place), label: "Guild chest".into(), takes: true, keys: false }] });
    }
    Ok(found)
}

/// The number of a base, when this storage is one.
pub fn base_of(id: &str) -> Option<Guid> { hex::decode(id).ok()?.try_into().ok() }

pub const AXES: [(&str, &str); 3] = [("baseX", "East and west (X)"), ("baseY", "North and south (Y)"), ("baseZ", "Height (Z)")];

pub fn sheet(player: &str, storage: &Storage, world: &World, level: &Save, others: &[&str]) -> Result<Sheet> {
    let mut sheet = Sheet { id: format!("{player}|{}", storage.id), file: player.into(), name: storage.name.clone(), place: world.name.clone(), apart: APART.to_vec(), ..Sheet::default() };
    sheet.add = items().categories();
    let rooms: i64 = storage.kept.iter().filter_map(|kept| kept.place).map(|place| bag_at(level, place).map(|bag| whole(bag, "SlotNum"))).sum::<Result<i64>>()?;
    show_items(&mut sheet, &storage.kept, level, true)?;
    sheet.about = vec![json!(["Storages", storage.kept.len().to_string()]), json!(["Slots used", format!("{} of {rooms}", sheet.items.len())])];
    if let Some(place) = base_of(&storage.id).and_then(|id| bases::place(level, &id)) {
        const GROUP: &str = "Where the base is";
        for ((key, label), now) in AXES.iter().zip(place) { sheet.fields.push(labeled(field(key, now.round() as i64, GROUP, -bases::FARTHEST, bases::FARTHEST), label)) }
        sheet.warnings.push("100 is one metre. Everything that was built moves together, and the ground does not follow: add 200 to 500 to the height if a part would be inside a hill.".into());
        if !others.is_empty() {
            let choices: Vec<&str> = std::iter::once("Leave it here only").chain(others.iter().copied()).collect();
            sheet.panels_name = "Copy the base";
            sheet.panels.push(panel("copy", "Copy this base to another world", vec![choice("to", "Build it again in", Some(0), &choices)], "At the same place of the other world, with everything that was built and what the chests hold. The Pals at work, the eggs and the shops stay here. That world must not have a base too close to this place."));
        }
    }
    let stacks = sheet.stacks();
    sheet.button("stacks", "Fill every stack", "bag", "The most of each thing in this storage.", json!({ "quantities": stacks }));
    Ok(sheet)
}
