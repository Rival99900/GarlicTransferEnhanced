//! Michael, Franklin and Trevor: money, skills, body, weapons, clothes.
use super::super::resident_evil_classics::tick_all;
use super::*;

const ABILITIES: [(&str, &str); 7] = [("STAMINA", "Stamina"), ("SHOOTING_ABILITY", "Shooting"), ("STRENGTH", "Strength"), ("STEALTH_ABILITY", "Stealth"), ("FLYING_ABILITY", "Flying"), ("WHEELIE_ABILITY", "Driving"), ("LUNG_CAPACITY", "Lung capacity")];
const RICH: i64 = i32::MAX as i64;

/// The structure of the three characters, then one list of three values for each field.
const PED: u32 = 0x6228_52C8;
const HEALTH: u32 = 0xCC13_AAD0;
const ARMOUR: u32 = 0x9CDB_82CB;

/// The weapon of the first and of the second place: what is between them is one place.
const PLACES: [u32; 2] = [0x6DBF_BC23, 0x7866_D171];
const TINTS: [&str; 8] = ["Normal", "Green", "Gold", "Pink", "Army", "LSPD", "Orange", "Platinum"];
const NO_TINT: [&str; 3] = ["WEAPON_STUNGUN", "WEAPON_FIREWORK", "WEAPON_RAILGUN"];
/// Saves of the first versions keep the tint and the attachments in one number.
const PACKED: u32 = 20;
/// More than any weapon carries: found in the saves of players. The game brings it back down after a while.
const ENDLESS: i64 = 9_999_999;
const GUN_SHOP: &str = "Ammu-Nation";

/// (label, component, or 14 for what is worn on the head, where on the head, groups of the wardrobe)
const OUTFIT: [(&str, i64, i64, &str); 10] = [
    ("Top", 3, -1, "TORSO"), ("Shirt or vest underneath", 11, -1, "JBIB"), ("Trousers or shorts", 4, -1, "LEGS"), ("Shoes", 6, -1, "FEET"), ("Tie, watch or extra", 8, -1, "SPEC"), ("Mask", 9, -1, "SPEC2_"), ("T-shirt print", 10, -1, "DECL"),
    ("Hat, helmet or mask", PROP, 0, "PROP"), ("Glasses", PROP, 1, "PROP"), ("Earrings", PROP, 2, "PROP"),
];
const PROP: i64 = 14;
const WARDROBE: [(&str, &[&str]); 11] = [
    ("Hairstyles", &["HAIR"]), ("Beards and stubble", &["BEARD"]), ("Shirts and torsos", &["TORSO"]), ("Jackets and tops", &["JBIB"]), ("Trousers and shorts", &["LEGS"]), ("Shoes", &["FEET"]),
    ("Hats and helmets", &["PROP0"]), ("Glasses", &["PROP1"]), ("Ear pieces", &["PROP2"]), ("Outfits", &["OUTF"]), ("Other accessories", &["HEAD", "HAND", "TEETH", "SPEC", "SPEC2_", "DECL"]),
];
const GROUPS: usize = 40;

// ── The body ──

/// (key, label, place, highest, note)
fn body(save: &Save, who: usize) -> Vec<(&'static str, &'static str, Node, i64, &'static str)> {
    let Some(ped) = save.pso.child(&save.script, PED) else { return Vec::new() };
    let of = |name: u32| save.pso.child(&ped, name).and_then(|list| save.pso.children(&list).get(who).copied());
    [
        ("Health", "Health (%)", of(HEALTH), 100, ""), ("Armour", "Armour (%)", of(ARMOUR), 100, ""), ("Ability", "Special ability bar (%)", of(joaat("SPEC_AB_UNLOCK")), 100, ""),
        ("Wanted", "Wanted level", of(joaat("LAST_KNOWN_WANTED")), 5, "The stars the police gave when you last played this character."),
    ].into_iter().filter_map(|(key, label, place, high, note)| Some((key, label, place?, high, note))).collect()
}

fn amount(save: &Save, place: &Node) -> i64 { if place.kind == pso::Kind::Float { save.pso.float(place).round() as i64 } else { save.pso.int(place).into() } }

// ── The weapons ──

/// A weapon of the game, and the numbers of its place for one character: weapon, ammo, then what is fitted.
struct Weapon { index: usize, row: &'static Value, place: Vec<Node> }

impl Weapon {
    fn id(&self) -> &'static str { self.row[0].text() }
    fn name(&self) -> &'static str { self.row[1].text() }
    fn most(&self) -> i64 { self.row[5].as_i64().unwrap_or(0) }
    fn owned(&self, save: &Save) -> bool { save.pso.int(&self.place[0]) as u32 == small(self.id()) }
    fn has_tint(&self) -> bool { matches!(self.place.len(), 3 | 5) && !NO_TINT.contains(&self.id()) && !matches!(self.row[2].text(), "Melee" | "Thrown" | "Other") }

    fn fitted(&self, save: &Save) -> i32 { if self.place.len() == 5 { save.pso.int(&self.place[2]) } else { save.pso.int(&self.place[2]) & low_bits(PACKED) } }

    fn tint(&self, save: &Save) -> usize {
        if self.place.len() == 5 { return (save.pso.int(&self.place[3]).max(0) as usize).min(TINTS.len() - 1) }
        let bits = save.pso.int(&self.place[2]) >> PACKED;
        (0..TINTS.len()).find(|tint| bits >> tint & 1 == 1).unwrap_or(0)
    }

    fn set_tint(&self, save: &mut Save, tint: usize) -> Result<()> {
        if self.place.len() == 5 { return save.pso.put(&self.place[3], tint as i64) }
        let kept = self.fitted(save);
        save.pso.put(&self.place[2], i64::from(kept | 1 << (PACKED as usize + tint)))
    }

    /// The best of each part: the biggest magazine, the best scope, and the light, the suppressor and the grip.
    fn best(&self, save: &Save) -> i32 {
        let parts = crate::js::list(&self.row[7]);
        let bit = |part: &Value| 1 << part[0].as_i64().unwrap_or(0);
        parts.iter().fold(self.fitted(save), |now, part| match part[2].text() {
            group @ ("clip" | "scope") => {
                let all: Vec<&Value> = parts.iter().filter(|other| other[2].text() == group).collect();
                let none = all.iter().fold(now, |now, other| now & !bit(other));
                none | all.last().map_or(0, |best| bit(best))
            }
            "" if part[1].text() != "Rail cover" => now | bit(part),
            _ => now,
        })
    }

    fn give(&self, save: &mut Save) -> Result<()> {
        if self.owned(save) { return Ok(()) }
        save.pso.put(&self.place[0], small(self.id()).into())?;
        save.pso.put(&self.place[1], self.most())?;
        let rest: &[i64] = match self.place.len() { 5 => &[0, 0, -1], 3 => &[1 << PACKED], _ => &[] };
        for (index, place) in self.place.iter().skip(2).enumerate() { save.pso.put(place, rest.get(index).copied().unwrap_or(0))? }
        Ok(())
    }
}

/// Where a row of the table keeps the place of a weapon: on PC, and on PS4.
const LAYOUTS: [usize; 2] = [4, 8];

/// The places of each table of a character, cut in weapons.
fn tables(save: &Save, who: usize) -> Vec<Vec<Vec<Node>>> {
    let Some(character) = save.pso.find(&save.script, joaat("WEAPONS")).and_then(|root| save.pso.children(&root).into_iter().filter(Node::is_structure).nth(who)) else { return Vec::new() };
    save.pso.children(&character).into_iter().filter(Node::is_structure).map(|list| {
        let numbers = save.pso.children(&list);
        let step = numbers.iter().position(|number| number.name == PLACES[1]).filter(|step| *step > 1 && numbers.len().is_multiple_of(*step) && numbers[0].name == PLACES[0] && numbers.iter().all(Node::is_int));
        step.map_or_else(Vec::new, |step| numbers.chunks(step).map(<[Node]>::to_vec).collect())
    }).collect()
}

/// The weapons this save has a place for. The PC and the PS4 do not have the same
/// order: the right one is the one the weapons of the three characters agree with.
/// The oldest saves agree with neither: only the weapons they hold can be changed.
fn weapons(save: &Save, who: usize) -> Vec<Weapon> {
    let all: Vec<Vec<Vec<Vec<Node>>>> = (0..WHO.len()).map(|who| tables(save, who)).collect();
    let held = |place: &[Node]| save.pso.int(&place[0]) as u32;
    let place_of = |tables: &[Vec<Vec<Node>>], row: &Value, layout: usize| Some(tables.get(row[3].as_u64()? as usize)?.get(row[layout].as_u64()? as usize)?.clone());
    let agrees = |layout: usize| all.iter().all(|tables| rows("weapons", "weapons").iter().all(|row| place_of(tables, row, layout).is_none_or(|place| held(&place) == 0 || held(&place) == small(row[0].text()))));
    let console = save.head.len() == BODIES[0];
    let layout = [LAYOUTS[usize::from(console)], LAYOUTS[usize::from(!console)]].into_iter().find(|layout| agrees(*layout));
    let Some(mine) = all.get(who) else { return Vec::new() };
    rows("weapons", "weapons").iter().enumerate().filter_map(|(index, row)| {
        let place = match layout { Some(layout) => place_of(mine, row, layout), None => mine.iter().flatten().find(|place| held(place) == small(row[0].text())).cloned() }?;
        Some(Weapon { index, row, place })
    }).collect()
}

/// Whether the gun shop sells a weapon: a bit of a statistic. (statistic, bit)
fn sold(who: usize, row: &Value) -> Option<(String, i64)> { row[6].as_i64().filter(|number| *number > 0).map(|number| (format!("SP{who}_WEAP_UNLOCK_{}", number / 32), number % 32)) }

fn not_sold(save: &Save, who: usize) -> Option<usize> {
    let bits: Vec<i64> = rows("weapons", "weapons").iter().filter_map(|row| sold(who, row)).filter_map(|(stat, bit)| save.stat(&stat).map(|now| i64::from(now) >> bit & 1)).collect();
    (!bits.is_empty()).then(|| bits.iter().filter(|bit| **bit == 0).count())
}

// ── The clothes ──

/// A line of what is worn: the model, the colour, the number in the shop, and the choices.
struct Worn { key: usize, label: &'static str, group: &'static str, prop: bool, model: Node, colour: Node, tracked: Option<Node>, items: Vec<&'static Value> }

fn worn(save: &Save, who: usize) -> Vec<Worn> {
    let Some(info) = save.named(&["PP_INFO_STRUCT"]) else { return Vec::new() };
    let Some(person) = save.pso.child(&info, joaat("VARIATIONS")).and_then(|all| save.pso.children(&all).get(who).copied()) else { return Vec::new() };
    let list = |name: &str| save.pso.child(&person, joaat(name)).map(|list| save.pso.children(&list)).unwrap_or_default();
    let (models, colours, props, tints) = (list("DRAWABLE_VARIATION"), list("TEXTURE_VARIATION"), list("PROP_INDEX"), list("PROP_TEXTURE"));
    let tracked = save.pso.child(&info, joaat("TRACKED_COMPS")).map(|list| save.pso.children(&list)).unwrap_or_default();
    OUTFIT.iter().enumerate().filter_map(|(key, (label, slot, anchor, group))| {
        let prop = *slot == PROP;
        let place = if prop { *anchor } else { *slot } as usize;
        let (model, colour) = if prop { (props.get(place)?, tints.get(place)?) } else { (models.get(place)?, colours.get(place)?) };
        let mut items: Vec<&Value> = rows("clothes", "clothes").iter().filter(|row| row[0] == who && row[1] == *slot && row[5] == *anchor).collect();
        items.sort_by_key(|row| row[2].as_i64());
        let tracked = if prop { None } else { tracked.get(place).and_then(|list| save.pso.children(list).get(who).copied()) };
        (!items.is_empty() && model.is_int() && colour.is_int()).then_some(Worn { key, label, group, prop, model: *model, colour: *colour, tracked, items })
    }).collect()
}

impl Worn {
    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = if self.prop { vec!["Nothing".into()] } else { Vec::new() };
        for row in &self.items {
            // The colours of one design often have the same name.
            let name = row[6].text();
            let same = names.iter().filter(|other| other.as_str() == name || other.starts_with(&format!("{name} ("))).count();
            names.push(if same > 0 { format!("{name} ({})", same + 1) } else { name.into() });
        }
        names
    }

    fn now(&self, save: &Save) -> i64 {
        let (model, colour) = (save.pso.int(&self.model), save.pso.int(&self.colour));
        if self.prop && model < 0 { return 0 }
        self.items.iter().position(|row| row[3] == model && row[4] == colour).map_or(-1, |index| index as i64 + i64::from(self.prop))
    }

    fn wear(&self, save: &mut Save, who: usize, choice: i64) -> Result<()> {
        if self.prop && choice == 0 {
            save.pso.put(&self.model, -1)?;
            return save.pso.put(&self.colour, -1);
        }
        let row = usize::try_from(choice - i64::from(self.prop)).ok().and_then(|index| self.items.get(index)).ok_or_else(|| Error::new("Unknown piece of clothing."))?;
        let number = |index: usize| row[index].as_i64().unwrap_or(0);
        save.pso.put(&self.model, number(3))?;
        save.pso.put(&self.colour, number(4))?;
        if let Some(tracked) = &self.tracked { save.pso.put(tracked, number(2))? }
        // What is worn is in the wardrobe too.
        if let Some((_, owned)) = group(save, who, &format!("{}{}", self.group, number(2) / 32)) { let now = save.pso.int(&owned); save.pso.put(&owned, i64::from(now | 1 << (number(2) % 32)))? }
        Ok(())
    }
}

/// A group of 32 clothes: the ones the shops sell, and the ones the character has.
fn group(save: &Save, who: usize, name: &str) -> Option<(Node, Node)> {
    let group = save.named(&["COMPONENTS_ARRAY", &format!("SP{who}"), name])?;
    Some((save.pso.child(&group, joaat("AVAILABLE"))?, save.pso.child(&group, joaat("ACQUIRED"))?))
}

fn wardrobe(save: &Save, who: usize, prefixes: &[&str]) -> Vec<(Node, Node)> {
    let Some(all) = save.named(&["COMPONENTS_ARRAY", &format!("SP{who}")]) else { return Vec::new() };
    let names: Vec<u32> = prefixes.iter().flat_map(|prefix| if prefix.ends_with(|last: char| last.is_ascii_digit()) { vec![joaat(prefix)] } else { std::iter::once(joaat(prefix)).chain((0..GROUPS).map(|number| joaat(&format!("{prefix}{number}")))).collect() }).collect();
    save.pso.children(&all).into_iter().filter(|group| names.contains(&group.name)).filter_map(|group| Some((save.pso.child(&group, joaat("AVAILABLE"))?, save.pso.child(&group, joaat("ACQUIRED"))?))).collect()
}

// ── The page ──

pub fn sheet(save: &Save, who: usize, file: &str) -> Result<Value> {
    let stat = |name: &str| save.stat(&format!("SP{who}_{name}"));
    let mut fields = Vec::new();
    let cash = i64::from(stat("TOTAL_CASH").unwrap_or(0));
    fields.push(field("Money", cash, "Money", 0, RICH));
    for (key, label) in ABILITIES { if let Some(now) = stat(key) { fields.push(labeled(field(key, now, "Skills", 0, i64::from(now).max(100)), label)) } }
    for (key, label, place, high, note) in body(save, who) {
        let now = amount(save, &place);
        let shown = labeled(field(key, now, "Body", 0, high.max(now)), label);
        fields.push(if note.is_empty() { shown } else { noted(shown, note) });
    }
    let arms = weapons(save, who);
    let owned: Vec<&Weapon> = arms.iter().filter(|weapon| weapon.owned(save)).collect();
    let inventory: Vec<Value> = owned.iter().map(|weapon| {
        let (ammo, most) = (i64::from(save.pso.int(&weapon.place[1])), weapon.most());
        let mut item = json!({ "ref": weapon.index.to_string(), "id": weapon.index, "name": weapon.name(), "category": weapon.row[2], "quantity": if most > 0 { ammo } else { 1 }, "max": if most > 1 { ENDLESS.max(ammo) } else { 1 }, "editable": most > 1, "stack": most > 1, "gun": most > 1, "removable": true, "movable": false, "replaceable": false });
        if weapon.has_tint() { item["infusion"] = weapon.tint(save).into() }
        item
    }).collect();
    let mut panels = Vec::new();
    let clothes: Vec<Value> = worn(save, who).iter().map(|line| { let names = line.names(); json!({ "key": line.key.to_string(), "label": line.label, "value": line.now(save), "options": names, "none": "Not from a shop" }) }).collect();
    if !clothes.is_empty() { panels.push(panel("outfit", "Clothes worn now", clothes, "The clothes the shops of the story sell. What you put on goes in the wardrobe too.")) }
    let shelves: Vec<Value> = WARDROBE.iter().enumerate().filter_map(|(index, (label, prefixes))| {
        let groups = wardrobe(save, who, prefixes);
        let count = |of: &dyn Fn(i32, i32) -> i32| groups.iter().map(|(sold, had)| of(save.pso.int(sold), save.pso.int(had)).count_ones()).sum::<u32>();
        let (all, had) = (count(&|sold, _| sold), count(&|sold, had| sold & had));
        (all > 0).then(|| noted(toggle(index, label, had >= all), &format!("{had} of the {all} the shops sell.")))
    }).collect();
    if !shelves.is_empty() { panels.push(panel("wardrobe", "Wardrobe", shelves, "Every piece the shops sell now, in the wardrobe.")) }
    let mut shop: Vec<Value> = owned.iter().filter(|weapon| matches!(weapon.place.len(), 3 | 5) && crate::js::list(&weapon.row[7]).iter().any(|part| !matches!(part[2].text(), "finish" | "style"))).map(|weapon| toggle(format!("fit{}", weapon.index), &format!("{}: every attachment", weapon.name()), weapon.best(save) == weapon.fitted(save))).collect();
    if let Some(left) = not_sold(save, who) { shop.insert(0, noted(toggle("sold", "Every weapon for sale", left == 0), &if left == 0 { "Nothing is locked.".into() } else { format!("{left} are still locked.") })) }
    if !shop.is_empty() { panels.push(panel("shop", GUN_SHOP, shop, "The biggest magazine, the best scope, the flashlight, the suppressor and the grip.")) }
    let mut presets = Vec::new();
    if cash < RICH { presets.push(preset("money", "$2,147,483,647", "soul", "The most the game can count.", json!({ "fields": { "Money": RICH } }))) }
    let low = |group: &str| -> Map<String, Value> { fields.iter().filter(|field| field["group"] == group && field["key"] != "Wanted" && field["value"].as_i64().is_some_and(|now| now < 100)).map(|field| (field["key"].string(), 100.into())).collect() };
    let (skills, mut tough) = (low("Skills"), low("Body"));
    if !skills.is_empty() { presets.push(preset("skills", "Every skill at 100%", "star", "Stamina, shooting, strength, stealth, flying, driving and lungs.", json!({ "fields": skills }))) }
    if fields.iter().any(|field| field["key"] == "Wanted" && field["value"] != 0) { tough.insert("Wanted".into(), 0.into()); }
    if !tough.is_empty() { presets.push(preset("body", "In top shape", "heart", "Health, armour and special ability at 100%, and no police behind you.", json!({ "fields": tough }))) }
    let missing: Vec<Value> = arms.iter().filter(|weapon| !weapon.owned(save)).map(|weapon| json!({ "id": weapon.index, "name": weapon.name(), "category": weapon.row[2], "quantity": weapon.most().max(1) })).collect();
    let short: Map<String, Value> = owned.iter().filter(|weapon| weapon.most() > 1 && i64::from(save.pso.int(&weapon.place[1])) < weapon.most()).map(|weapon| (weapon.index.to_string(), weapon.most().into())).collect();
    if !missing.is_empty() || !short.is_empty() { presets.push(preset("weapons", "Every weapon, with all its ammo", "ammo", "The most ammo the game lets you carry.", json!({ "add": missing, "quantities": short }))) }
    presets.extend(tick_all("shop", "Every attachment, and nothing locked at Ammu-Nation", "gem", "For the weapons already in the save.", &panels, &["shop"]));
    presets.extend(tick_all("wardrobe", "The whole wardrobe", "bag", "Every piece the shops sell.", &panels, &["wardrobe"]));
    let categories = if arms.is_empty() { Vec::new() } else { rows("weapons", "weapons").iter().map(|row| row[2].text()).fold(Vec::new(), |mut all, name| { if !all.contains(&name) { all.push(name) } all }) };
    let hours = save.long(&format!("SP{who}_TOTAL_PLAYING_TIME")).map(|time| time / 3_600_000).filter(|hours| *hours < 100_000);
    Ok(json!({ "id": who.to_string(), "file": file, "name": WHO[who], "place": "Character", "slot": who + 1, "fields": fields, "inventory": inventory, "canAdd": categories, "separateCopies": ["Melee", "Other"], "infusions": TINTS, "infusionLabel": "Tint", "panels": panels, "panelsName": "Clothes and shop",
        "places": [], "groups": [], "presets": presets, "warnings": [], "parking": cars::parking(save, who),
        "about": [["Weapons", format!("{} / {}", owned.len(), arms.len())], ["Kills", stat("KILLS").unwrap_or(0).to_string()], ["Played", hours.map_or_else(|| "?".into(), |hours| format!("{hours} h"))]] }))
}

pub fn apply(save: &mut Save, who: usize, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes, "fields") {
        if key == "Money" {
            let value = clamp(value, 0, RICH, "Money")?;
            save.set_stat(&format!("SP{who}_TOTAL_CASH"), value)?;
            done.push(format!("Money of {} = {value}", WHO[who]));
        } else if let Some((name, label)) = ABILITIES.iter().find(|ability| ability.0 == key) {
            let value = clamp(value, 0, 100, label)?;
            save.set_stat(&format!("SP{who}_{name}"), value)?;
            done.push(format!("{label} of {} = {value}", WHO[who]));
        } else if let Some((_, label, place, high, _)) = body(save, who).into_iter().find(|line| line.0 == key) {
            let value = clamp(value, 0, high, label)?;
            save.pso.put(&place, value)?;
            done.push(format!("{label} of {} = {value}", WHO[who]));
        } else { bail!("Unknown value {key}.") }
    }
    let arms = weapons(save, who);
    let weapon = |reference: &str| reference.parse::<usize>().ok().and_then(|index| arms.iter().find(|weapon| weapon.index == index)).ok_or_else(|| Error::new("This weapon has no place in this save."));
    for reference in list(changes, "remove") {
        let weapon = weapon(reference.text())?;
        for place in &weapon.place { save.pso.put(place, 0)? }
        done.push(format!("{} removed", weapon.name()));
    }
    for item in list(changes, "add") {
        let weapon = weapon(&item.key("id").string())?;
        weapon.give(save)?;
        if weapon.most() > 1 && !item.key("quantity").is_null() { save.pso.put(&weapon.place[1], clamp(item.key("quantity"), 0, ENDLESS, weapon.name())?)? }
        if weapon.has_tint() { if let Some(tint) = item.key("infusion").as_u64() { weapon.set_tint(save, (tint as usize).min(TINTS.len() - 1))? } }
        done.push(format!("{} added", weapon.name()));
    }
    for (reference, value) in each(changes, "quantities") {
        let weapon = weapon(reference)?;
        let now = i64::from(save.pso.int(&weapon.place[1]));
        let value = clamp(value, 0, if weapon.most() > 1 { ENDLESS.max(now) } else { 1 }, weapon.name())?;
        if !weapon.owned(save) { return gone() }
        save.pso.put(&weapon.place[1], value)?;
        done.push(format!("{} x{value}", weapon.name()));
    }
    for (reference, value) in each(changes, "infusions") {
        let weapon = weapon(reference)?;
        if !weapon.owned(save) || !weapon.has_tint() { return gone() }
        let tint = clamp(value, 0, TINTS.len() as i64 - 1, "Tint")? as usize;
        weapon.set_tint(save, tint)?;
        done.push(format!("{}: {} tint", weapon.name(), TINTS[tint].to_lowercase()));
    }
    let panels = changes.key("panels");
    for (key, value) in each(panels, "shop") {
        if !on(value) { continue }
        if key == "sold" {
            for (stat, bit) in rows("weapons", "weapons").iter().filter_map(|row| sold(who, row)) { if let Some(now) = save.stat(&stat) { save.set_stat(&stat, i64::from(now | 1 << bit))? } }
            done.push(format!("Every weapon for sale to {}", WHO[who]));
        } else {
            let weapon = weapon(key.trim_start_matches("fit"))?;
            let best = weapon.best(save);
            let packed = if weapon.place.len() == 5 { 0 } else { save.pso.int(&weapon.place[2]) & !low_bits(PACKED) };
            if weapon.owned(save) { save.pso.put(&weapon.place[2], i64::from(best | packed))? }
            done.push(format!("{}: every attachment", weapon.name()));
        }
    }
    let lines = worn(save, who);
    for (key, value) in each(panels, "outfit") {
        let line = lines.iter().find(|line| line.key.to_string() == key).ok_or_else(|| Error::new("Unknown piece of clothing."))?;
        let names = line.names();
        let choice = clamp(value, 0, names.len() as i64 - 1, line.label)?;
        line.wear(save, who, choice)?;
        done.push(format!("{} wears {}", WHO[who], names[choice as usize]));
    }
    for (key, value) in each(panels, "wardrobe") {
        let (label, prefixes) = key.parse::<usize>().ok().and_then(|index| WARDROBE.get(index)).ok_or_else(|| Error::new("Unknown shelf."))?;
        if !on(value) { continue }
        for (sold, had) in wardrobe(save, who, prefixes) { let all = save.pso.int(&had) | save.pso.int(&sold); save.pso.put(&had, all.into())? }
        done.push(format!("{label}: everything for {}", WHO[who]));
    }
    Ok(())
}
