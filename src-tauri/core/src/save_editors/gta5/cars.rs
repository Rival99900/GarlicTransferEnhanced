//! The vehicles of the garages of the story, of the hangars, of the docks and of
//! the helipads: what is parked, its paint, its lights, its parts, its plate.
use super::*;

const GARAGES: [u32; 2] = [0x7219_4FCC, 0x58DA_F7C3];
const PLACES: u32 = 0x2653_3C8A;
/// A parked car: position, model, direction, health, used twice, plate style, then its look.
const POSITION: [u32; 3] = [0xDC34_682B, 0x5D62_EA92, 0x48A1_C110];
const DIRECTION: [u32; 2] = [0x084D_B6A8, 0xE86E_76CE];
const MODEL: u32 = 0x55F7_497A;
const HEALTH: [u32; 2] = [0x4C2A_A15F, 0xA8F4_5122];
const USED: [u32; 2] = [0x6531_DDC5, 0x23D3_A43F];
const PLATE_STYLE: u32 = 0x168E_3FEC;
const LESS_ONE: u32 = 0x2EFC_B9E1;
const EMPTY_LESS_ONE: u32 = 0xFB04_54C0;
const LOOK: u32 = 0xCFF7_4A31;
const LOOK_FULL: u32 = 0x8EA8_46D0;
/// The plate is in the car itself, after its numbers.
const PLATE: usize = 98;
const PLATE_SIZE: usize = 8;

/// In the look: the list of the parts, how many, the tyres, then the colours and the rest.
const PARTS: usize = 8;
const PART_COUNT: usize = 16;
const TYRES: usize = 24;
const PAINT: usize = 27;
const SMOKE: usize = 33;
const NEON: usize = 36;
const NEON_SIDES: usize = 39;
const TINT: usize = 40;
const WHEELS: usize = 41;
const KIT: usize = 42;
const STOCK: u8 = 255;
const NO_KIT: u16 = 0xFFFF;
const PAINTS: usize = 6;
/// The paint of the rims of a new car.
const ALLOY: u8 = 156;

/// The garage of each safehouse: its number, its owner, and where the game parks the two cars.
type Spot = [f32; 5];
const HOUSES: [(u32, &str, usize, [Option<Spot>; 2]); 6] = [
    (360_562_957, "Michael's house, Rockford Hills", 0, [Some([-811.9601, 188.97633, 71.89587, -92.0, -38.0]), Some([-812.112, 185.49031, 71.71477, -91.0, -40.0])]),
    (2_175_093_583, "Trevor's trailer, Sandy Shores", 2, [Some([1968.3551, 3820.8054, 31.965816, 82.0, 56.0]), Some([1970.3564, 3824.8516, 31.847128, 96.0, 25.0])]),
    (3_774_828_611, "Trevor's apartment, Vespucci Beach", 2, [Some([-1151.1544, -1530.3187, 3.8096159, 56.0, -82.0]), None]),
    (1_066_626_361, "Vanilla Unicorn", 2, [Some([140.88826, -1279.8905, 29.040127, 84.0, 53.0]), Some([143.6936, -1285.0824, 29.035297, 85.0, 52.0])]),
    (4_019_785_634, "Franklin's aunt's house, Strawberry", 1, [Some([-26.190565, -1427.0371, 30.254105, -6.0, -99.0]), Some([-23.381763, -1428.9832, 30.328018, -10.0, -99.0])]),
    (2_393_745_202, "Franklin's house, Vinewood Hills", 1, [Some([22.773432, 545.47797, 175.60344, -95.0, 29.0]), Some([20.689054, 542.10986, 175.54683, -99.0, -8.0])]),
];

/// Hangar, dock and helipad of each one, in the order of the save.
const OTHERS: [u32; 2] = [0x943A_0A56, 0xC363_0453];
const YARDS: [(&str, usize, &str); 9] = [
    ("Hangar, Los Santos International", 0, "Planes"), ("Hangar, Los Santos International", 1, "Planes"), ("Hangar, Sandy Shores airfield", 2, "Planes"), ("Boat dock, Puerto Del Sol", 0, "Boats"), ("Boat dock, Puerto Del Sol", 1, "Boats"), ("Boat dock, Puerto Del Sol", 2, "Boats"),
    ("Helipad, Vespucci heliport", 0, "Helicopters"), ("Helipad, Vespucci heliport", 1, "Helicopters"), ("Helipad, Sandy Shores", 2, "Helicopters"),
];
/// In them: model, four paints, colour of the smoke, livery, and what the game notes for a bought one.
const YARD: [u32; 10] = [0x102C_F7E5, 0xC47A_9511, 0xF2CB_71B2, 0x5C53_1690, 0x8EBD_7B64, 0x5953_387A, 0x419A_88F1, 0xB04B_6651, 0x2D1E_0949, 0x58DC_0971];
const YARD_BOUGHT: i64 = 4_194_304;

// ── What fits which car ──

/// Engine, brakes, transmission, armour, suspension and horn: the most levels of each.
const LEVELS: [(&str, usize, i64); 6] = [("engine", 4, 4), ("brakes", 5, 3), ("gearbox", 6, 3), ("armour", 7, 5), ("suspension", 8, 4), ("horn", 9, 58)];
/// Parts that are not a choice of the body.
const NOT_BODY: [&str; 16] = ["engine", "brakes", "gearbox", "armour", "horn", "suspension", "nitrous", "turbo", "subwoofer", "tyre_smoke", "hydraulics", "xenon_lights", "wheels", "wheels_rear", "livery_mod", "lightbar"];

fn part_names() -> impl Iterator<Item = &'static str> { rows("looks", "parts").iter().map(|row| row[0].text()) }

fn road(model: u32) -> Option<&'static Value> { let wanted = format!("{model:08X}"); rows("vehicles", "road").iter().find(|row| row[0] == wanted.as_str()) }

fn name_of(model: u32) -> String {
    let wanted = format!("{model:08X}");
    road(model).or_else(|| rows("vehicles", "others").iter().find(|row| row[0] == wanted.as_str())).map_or_else(|| "Other vehicle".into(), |row| row[1].string())
}

/// Where the levels start in the list of the car, and how many there are: a list stops where the next one starts.
fn levels(row: &Value) -> Vec<(&'static str, i64, i64)> {
    let start = |index: usize| row[index].as_i64().unwrap_or(-1);
    LEVELS.iter().map(|(part, index, most)| {
        let first = start(*index);
        let room = LEVELS.iter().map(|other| start(other.1)).filter(|other| *other > first).min().map_or(*most, |next| (next - first).min(*most));
        // A suspension with fewer levels has names we do not know.
        let count = if first < 0 || *part == "suspension" && room < 4 { 0 } else { room.max(0) };
        (*part, first, count)
    }).collect()
}

/// Every vehicle, with what it takes: [model, name, class, kit, [[part, first, count]], [[part, label, first, names]], [first, liveries]].
pub fn vehicles() -> Value {
    static ALL: OnceLock<Value> = OnceLock::new();
    ALL.get_or_init(|| {
        let names: Vec<&str> = part_names().collect();
        let roads = rows("vehicles", "road").iter().map(|row| {
            let body: Vec<Value> = crate::js::list(&row[10]).iter().filter_map(|part| { let name = names.get(part[0].as_u64()? as usize).filter(|name| !NOT_BODY.contains(name))?; Some(json!([name, part[1], part[2], part[3]])) }).collect();
            json!([row[0], row[1], row[2], row[3], levels(row), body, row[11]])
        });
        roads.chain(rows("vehicles", "others").iter().map(|row| json!([row[0], row[1], row[2]]))).collect()
    }).clone()
}

fn fits(row: &Value, part: &str, value: i64) -> bool {
    if value == i64::from(STOCK) || matches!(part, "turbo" | "xenon_lights" | "tyre_smoke") && value == 1 { return true }
    if part == "wheels" { return (0..60).contains(&value) }
    if part == "livery_mod" { return row[11][0].as_i64().is_some_and(|first| (first..first + crate::js::list(&row[11][1]).len() as i64).contains(&value)) }
    if let Some((_, first, count)) = levels(row).into_iter().find(|level| level.0 == part) { return (first..first + count).contains(&value) }
    let Some(index) = part_names().position(|name| name == part) else { return false };
    crate::js::list(&row[10]).iter().filter(|line| line[0] == index).any(|line| { let first = line[2].as_i64().unwrap_or(0); (first..first + line[3].as_i64().unwrap_or(crate::js::list(&line[3]).len() as i64)).contains(&value) })
}

// ── A place of a garage ──

struct Place { id: String, name: String, owner: usize, kind: &'static str, spot: Option<Spot>, node: Node }

fn places(save: &Save) -> Vec<Place> {
    let mut found = Vec::new();
    if let Some(list) = save.pso.path(&save.pso.root(), &GARAGES) {
        let garages: Vec<Vec<Node>> = save.pso.children(&list).iter().map(|garage| save.pso.children(garage)).collect();
        for (index, (number, name, owner, spots)) in HOUSES.iter().enumerate() {
            let Some(cars) = garages.iter().find(|garage| garage.first().is_some_and(|id| save.pso.int(id) as u32 == *number)).and_then(|garage| garage.iter().find(|node| node.name == PLACES)) else { continue };
            for (place, node) in save.pso.children(cars).into_iter().take(2).enumerate() {
                if save.pso.child(&node, LOOK).is_some() && save.pso.child(&node, MODEL).is_some() { found.push(Place { id: format!("g{index}-{place}"), name: format!("{name}, place {}", place + 1), owner: *owner, kind: "Road", spot: spots[place], node }) }
            }
        }
    }
    if let Some(list) = save.under(&OTHERS) {
        for (index, (node, (name, owner, kind))) in save.pso.children(&list).into_iter().zip(YARDS).enumerate() {
            if YARD.iter().all(|field| save.pso.child(&node, *field).is_some()) { found.push(Place { id: format!("y{index}"), name: name.into(), owner, kind, spot: None, node }) }
        }
    }
    found
}

impl Place {
    fn part(&self, save: &Save, name: u32) -> Result<Node> { save.pso.child(&self.node, name).ok_or_else(|| Error::new("This parking place is not like the others.")) }

    fn put(&self, save: &mut Save, name: u32, value: i64) -> Result<()> { let node = self.part(save, name)?; save.pso.put(&node, value) }

    fn is_road(&self) -> bool { self.kind == "Road" }

    fn model(&self, save: &Save) -> u32 { save.pso.child(&self.node, if self.is_road() { MODEL } else { YARD[0] }).map_or(0, |node| save.pso.int(&node) as u32) }

    fn look(&self, save: &Save) -> Result<usize> { Ok(self.part(save, LOOK)?.at) }

    /// Where the value of each part is.
    fn parts(&self, save: &Save) -> Result<Vec<(&'static str, usize)>> {
        let look = self.look(save)?;
        let Some((start, _)) = save.pso.follow(look + PARTS) else { return Ok(Vec::new()) };
        let names: Vec<(u32, &str)> = part_names().map(|name| (small(&format!("vmt_{name}")), name)).collect();
        let count = usize::from(save.pso.data.big16(look + PART_COUNT)?);
        Ok((0..count.min(64)).filter_map(|index| { let at = start + index * 8; let key = save.pso.data.big(at).ok()?; Some((names.iter().find(|name| name.0 == key)?.1, at + 4)) }).collect())
    }

    fn clear(&self, save: &mut Save) -> Result<()> {
        if !self.is_road() { return save.pso.clear(&self.node) }
        // The parts are behind a pointer that stays: only their values go back to stock.
        for node in save.pso.children(&self.node).into_iter().filter(|node| !node.is_structure()) { if !matches!(node.kind, pso::Kind::Text | pso::Kind::Wide(_) | pso::Kind::Array | pso::Kind::Other) { save.pso.put(&node, 0)? } }
        self.put(save, EMPTY_LESS_ONE, -1)?;
        let look = self.part(save, LOOK)?;
        for node in save.pso.children(&look) { if !matches!(node.kind, pso::Kind::Text | pso::Kind::Wide(_) | pso::Kind::Array | pso::Kind::Other | pso::Kind::Structure) { save.pso.put(&node, 0)? } }
        if let Some(full) = save.pso.child(&look, LOOK_FULL) { save.pso.put(&full, 255)? }
        save.pso.data.set(look.at + KIT, &NO_KIT.to_be_bytes())?;
        for (_, at) in self.parts(save)? { save.pso.data.set(at, &[STOCK])? }
        save.pso.data.set(self.node.at + PLATE, &[0; PLATE_SIZE])
    }

    fn park(&self, save: &mut Save, model: u32) -> Result<()> {
        self.clear(save)?;
        if !self.is_road() {
            let values = [i64::from(model as i32), 0, 0, 0, ALLOY.into(), 255, 255, 255, -1, YARD_BOUGHT];
            return YARD.iter().zip(values).try_for_each(|(field, value)| self.put(save, *field, value));
        }
        let Some(spot) = self.spot else { bail!("Nobody knows where the game parks a car here: this place can only be emptied.") };
        let row = road(model).ok_or_else(|| Error::new("Unknown vehicle."))?;
        for (field, value) in POSITION.iter().chain(&DIRECTION).zip(spot) {
            let node = self.part(save, *field)?;
            if node.kind == pso::Kind::Float { save.pso.put_float(&node, value)? } else { save.pso.put(&node, value as i64)? }
        }
        self.put(save, MODEL, model.into())?;
        for field in HEALTH { self.put(save, field, 1000)? }
        for field in USED { self.put(save, field, 1)? }
        self.put(save, LESS_ONE, -1)?;
        self.put(save, PLATE_STYLE, 1)?;
        // Two digits, three letters, three digits, like the cars of the game.
        let letter = |shift: u32| char::from(b'A' + (model >> shift) as u8 % 26);
        let plate = format!("{:02}{}{}{}{:03}", model % 100, letter(3), letter(11), letter(19), model / 100 % 1000);
        save.pso.data.set(self.node.at + PLATE, plate.as_bytes())?;
        let look = self.look(save)?;
        save.pso.data.set(look + PAINT, &[0, 0, 0, ALLOY])?;
        save.pso.data.set(look + SMOKE, &[255; 3])?;
        save.pso.data.set(look + TINT, &[STOCK])?;
        let wheels = match row[2].text() { "Motorcycles" => 6, "Super" => 7, "Muscle" => 1, "SUVs" => 3, "Off-Road" => 4, "Open Wheel" => 10, _ => 0 };
        save.pso.data.set(look + WHEELS, &[wheels])?;
        save.pso.data.set(look + KIT, &(row[3].as_u64().unwrap_or(NO_KIT.into()) as u16).to_be_bytes())
    }

    fn show(&self, save: &Save) -> Value {
        let model = self.model(save);
        let mut shown = json!({ "id": self.id, "place": self.name, "kind": self.kind, "canPark": !self.is_road() || self.spot.is_some(), "model": if model == 0 { String::new() } else { format!("{model:08X}") }, "name": if model == 0 { String::new() } else { name_of(model) } });
        if model == 0 { return shown }
        if !self.is_road() {
            shown["paint"] = YARD[1..5].iter().map(|field| save.pso.child(&self.node, *field).map_or(0, |node| save.pso.int(&node))).collect();
            return shown;
        }
        let Ok(look) = self.look(save) else { return shown };
        let bytes = |at: usize, count: usize| save.pso.data.get(look + at..look + at + count).unwrap_or_default().to_vec();
        let parts: Map<String, Value> = self.parts(save).unwrap_or_default().into_iter().map(|(name, at)| (name.into(), save.pso.data.byte(at).unwrap_or(STOCK).into())).collect();
        let plate = save.pso.data.get(self.node.at + PLATE..self.node.at + PLATE + PLATE_SIZE).unwrap_or_default().iter().filter(|byte| **byte != 0).map(|byte| char::from(*byte)).collect::<String>();
        let kit = save.pso.data.big16(look + KIT).unwrap_or(NO_KIT);
        for (key, value) in [
            ("paint", json!(bytes(PAINT, PAINTS))), ("smoke", json!(bytes(SMOKE, 3))), ("neon", json!(bytes(NEON, 3))), ("sides", json!(bytes(NEON_SIDES, 1)[0])), ("tint", json!(bytes(TINT, 1)[0])), ("wheels", json!(bytes(WHEELS, 1)[0])), ("tyres", json!(u8::from(bytes(TYRES, 1)[0] != 0))),
            ("plate", json!(plate.trim())), ("style", self.part(save, PLATE_STYLE).map(|node| save.pso.value(&node)).unwrap_or(0).into()), ("kit", json!(kit != NO_KIT && !parts.is_empty())), ("parts", parts.into()),
        ] { shown[key] = value }
        shown
    }

    fn change(&self, save: &mut Save, change: &Value, done: &mut Vec<String>) -> Result<()> {
        if on(change.key("empty")) {
            self.clear(save)?;
            done.push(format!("{}: emptied", self.name));
            return Ok(());
        }
        let wanted = change.key("model").text();
        if !wanted.is_empty() {
            let model = u32::from_str_radix(wanted, 16).map_err(|_| Error::new("Unknown vehicle."))?;
            // A hangar, a dock and a helipad take anything: seen in the saves of players.
            let known = road(model).is_some() || !self.is_road() && rows("vehicles", "others").iter().any(|row| row[0] == wanted);
            if !known { bail!("This vehicle does not fit here.") }
            self.park(save, model)?;
        }
        let model = self.model(save);
        if model == 0 { return Ok(()) }
        let byte = |value: &Value, high: i64, label: &str| clamp(value, 0, high, label).map(|value| value as u8);
        for (index, value) in each(change, "paint") {
            let index = index.parse::<usize>().ok().filter(|index| *index < if self.is_road() { PAINTS } else { 4 }).ok_or_else(|| Error::new("Unknown paint."))?;
            let value = byte(value, 254, "Paint")?;
            if self.is_road() { let at = self.look(save)? + PAINT + index; save.pso.data.set(at, &[value])? } else { self.put(save, YARD[1 + index], value.into())? }
        }
        if self.is_road() {
            let look = self.look(save)?;
            for (key, at, high) in [("tint", TINT, 255), ("sides", NEON_SIDES, 15), ("wheels", WHEELS, 12)] { if !change.key(key).is_null() { let value = byte(change.key(key), high, key)?; save.pso.data.set(look + at, &[value])? } }
            if !change.key("tyres").is_null() { let custom = u8::from(on(change.key("tyres"))); save.pso.data.set(look + TYRES, &[custom; 2])? }
            for (key, at) in [("smoke", SMOKE), ("neon", NEON)] {
                let colour = list(change, key);
                if colour.len() == 3 { for (index, value) in colour.iter().enumerate() { let value = byte(value, 255, key)?; save.pso.data.set(look + at + index, &[value])? } }
            }
            if !change.key("style").is_null() { let style = clamp(change.key("style"), 0, 12, "Plate")?; self.put(save, PLATE_STYLE, style)? }
            if !change.key("plate").is_null() {
                let text = change.key("plate").string().trim().to_uppercase();
                if text.len() > PLATE_SIZE || !text.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b' ') { bail!("A plate has 8 letters, digits or spaces at most.") }
                save.pso.data.set(self.node.at + PLATE, format!("{text:<8}").as_bytes())?;
            }
            if !change.key("parts").is_null() {
                let row = road(model).ok_or_else(|| Error::new("The parts of this vehicle are not known."))?;
                let places = self.parts(save)?;
                if save.pso.data.big16(look + KIT)? == NO_KIT || places.is_empty() { bail!("This vehicle takes no part.") }
                for (part, value) in each(change, "parts") {
                    let value = clamp(value, 0, 255, "Part")?;
                    if !fits(row, part, value) { bail!("This part does not fit the {}.", row[1].text()) }
                    let Some((_, at)) = places.iter().find(|place| place.0 == part) else { continue };
                    save.pso.data.set(*at, &[value as u8])?;
                    // A bike has the same rim on both wheels.
                    if part == "wheels" && row[2] == "Motorcycles" { if let Some((_, at)) = places.iter().find(|place| place.0 == "wheels_rear") { save.pso.data.set(*at, &[value as u8])? } }
                }
            }
        }
        done.push(format!("{}: {}{}", self.name, name_of(model), if wanted.is_empty() { " changed" } else { " parked" }));
        Ok(())
    }
}

/// The places of a character, for the page.
pub fn parking(save: &Save, who: usize) -> Value { places(save).iter().filter(|place| place.owner == who).map(|place| place.show(save)).collect() }

pub fn apply(save: &mut Save, who: usize, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let all = places(save);
    for (id, change) in changes.as_object().into_iter().flatten() {
        let place = all.iter().find(|place| place.id == *id && place.owner == who).ok_or_else(|| Error::new("This parking place is not in this save."))?;
        place.change(save, change, done)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_only_goes_on_the_cars_that_take_it() {
        let adder = road(small("adder")).unwrap();
        for (part, value, right) in [("engine", 0, true), ("engine", 3, true), ("engine", 4, false), ("turbo", 1, true), ("turbo", 2, false), ("wheels", 255, true), ("wheels", 60, false), ("door_l", 5, false), ("unknown", 1, false)] { assert_eq!(fits(adder, part, value), right, "{part} {value}") }
        let all = vehicles();
        assert!(all.as_array().unwrap().len() > 800 && all[0][4].as_array().unwrap().len() == LEVELS.len());
    }
}
