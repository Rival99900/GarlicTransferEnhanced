//! What the console of the game leaves in a save: `god`, `staminaboy`,
//! `staminapony`, infinite bombs and bolts, critical hits and adrenaline. The game
//! keeps them itself: invulnerability in the flags of Geralt (`immortalityFlags`,
//! read from real saves where `god` was on), the others as facts named
//! `debug_fact_…` that its scripts ask for.
use super::character::{edit_stream, player_stream, Rec, Stream};
use super::engine::error::Error as Failure;
use super::{noted, on, panel, toggle, Document, Js, Result, Value};

/// Invulnerable, in the first channel; knocked out and immortal are the two others.
const INVULNERABLE: i32 = 0x10000;
const OTHERS: i32 = 0x101;
const FLAGS: &str = "immortalityFlags";
const NEGATIVE: &str = "isImmuneToNegativeBuffs";

/// (key, fact, value of the fact, label, note)
const FACTS: [(&str, &str, i32, &str, &str); 6] = [
    ("stamina", "debug_fact_stamina_boy", 1, "Infinite stamina", "Signs, sprint and heavy blows no longer empty the yellow bar."),
    ("horse", "debug_fact_stamina_pony", 1, "Roach never gets tired", "Gallop for as long as you like."),
    ("bombs", "debug_fact_inf_bombs", 1, "Infinite bombs", ""),
    ("bolts", "debug_fact_inf_bolts", 1, "Infinite crossbow bolts", ""),
    ("critical", "debug_fact_critical_boy", 1, "Every hit is critical", ""),
    ("adrenaline", "debug_fact_focus_boy", 3, "Full adrenaline at every hit", "The three points at once."),
];

fn entity<'a>(document: &Document, stream: &'a Stream) -> Option<&'a Vec<Rec>> {
    stream.recs.iter().find_map(|rec| match rec { Rec::Block { name, kids } if document.name(*name) == Some("Entity") => Some(kids), _ => None })
}

fn held<'a>(document: &Document, kids: &'a [Rec], wanted: &str) -> Option<&'a [u8]> {
    kids.iter().find_map(|rec| match rec { Rec::Val { porp: true, name, data, .. } if document.name(*name) == Some(wanted) => Some(data.as_slice()), _ => None })
}

/// The flags of Geralt; nothing when this save does not hold them.
fn flags(document: &Document) -> Option<i32> {
    let stream = player_stream(document).ok()?;
    let kids = entity(document, &stream)?;
    Some(i32::from_le_bytes(held(document, kids, FLAGS)?.try_into().ok()?))
}

/// (key, on) of every cheat this save can hold.
pub fn read(document: &Document) -> Vec<(&'static str, bool)> {
    let mut found = Vec::new();
    if let Some(flags) = flags(document) { found.push(("god", flags & INVULNERABLE != 0)) }
    if let Ok(table) = document.facts_table() { found.extend(FACTS.iter().map(|(key, fact, ..)| (*key, table.get(fact).is_some_and(|fact| fact.sum() > 0)))) }
    found
}

pub fn shown(document: &Document) -> Option<Value> {
    let entries: Vec<Value> = read(document).into_iter().map(|(key, on)| {
        let (label, note) = FACTS.iter().find(|row| row.0 == key).map_or(("God mode", "Nothing can hurt Geralt, and no bad effect lasts on him."), |row| (row.3, row.4));
        if note.is_empty() { toggle(key, label, on) } else { noted(toggle(key, label, on), note) }
    }).collect();
    (!entries.is_empty()).then(|| panel("cheats", "Cheats", entries, "The game's own cheats, kept in the save. Untick one to turn it off."))
}

fn god(document: &mut Document, wanted: bool) -> Result<()> {
    Ok(edit_stream(document, |document, stream| {
        let missing = || Failure::Unverified("the flags of Geralt were not found".into());
        let [entity, flags, negative, count, truth] = ["Entity", FLAGS, NEGATIVE, "nP", "Bool"].map(|name| document.name_index(name));
        let kids = stream.recs.iter_mut().find_map(|rec| match rec { Rec::Block { name, kids } if Some(*name) == entity => Some(kids), _ => None }).ok_or_else(missing)?;
        let place = |kids: &[Rec], wanted: Option<u16>| kids.iter().position(|rec| matches!(rec, Rec::Val { name, .. } if Some(*name) == wanted));
        let at = place(kids, flags).ok_or_else(missing)?;
        if let Rec::Val { data, .. } = &mut kids[at] {
            let now = i32::from_le_bytes(data.as_slice().try_into().map_err(|_| missing())?);
            *data = (if wanted { now & !OTHERS | INVULNERABLE } else { now & !INVULNERABLE }).to_le_bytes().to_vec();
        }
        if let Some(at) = place(kids, negative) {
            if let Rec::Val { data, .. } = &mut kids[at] { *data = vec![wanted.into()] }
        } else if let (true, Some(name), Some(ty), Some(total), Some(before)) = (wanted, negative, truth, place(kids, count), place(kids, document.name_index("inputHandler"))) {
            // The game writes it just before the input handler, and counts its values.
            kids.insert(before, Rec::Val { porp: true, name, ty, data: vec![1] });
            if let Rec::Val { data, .. } = &mut kids[total] {
                let now = u32::from_le_bytes(data.as_slice().try_into().map_err(|_| missing())?);
                *data = (now + 1).to_le_bytes().to_vec();
            }
        }
        Ok(())
    })?)
}

pub fn change(document: &mut Document, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, now) in read(document) {
        let wanted = changes.key(key);
        if wanted.is_null() || on(wanted) == now { continue }
        let wanted = on(wanted);
        let label = match FACTS.iter().find(|row| row.0 == key) {
            Some((_, fact, value, label, _)) => {
                document.edit_facts(|table| {
                    if wanted { let time = table.latest_time(); table.set_value(fact, *value, time).map(|_| ()) } else { table.remove(fact); Ok(()) }
                })?;
                *label
            }
            None => { god(document, wanted)?; "God mode" }
        };
        done.push(format!("{label}: {}", if wanted { "on" } else { "off" }));
    }
    Ok(())
}
