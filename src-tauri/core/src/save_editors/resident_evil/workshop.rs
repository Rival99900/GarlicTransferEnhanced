//! Resident Evil Requiem: the parts of the weapons.
//!
//! A part on a weapon is a hidden item of the same inventory, and a line that says on which
//! weapon it is, in which socket, and at which of its three levels. Read in the saves of two
//! players; what goes on what was compared with the upgrade list of Game8.
use super::engine::{boolean, list as classes, signed, text, unsigned};
use super::requiem::{board_mut, cell, code_of, known, name_of, owner, plain, rounds, row_by_code};
use super::seven::wide_hash;
use super::*;

pub const LEVELS: i64 = 3;
/// (socket, its name, the start of the codes it takes)
const SOCKETS: [(&str, &str, &str); 9] = [
    ("SocketA", "Sight", "it30_00_4"), ("SocketE", "Muzzle and barrel", "it30_00_5"), ("SocketG", "Magazine", "it30_00_10"), ("SocketK", "Magazine catch", "it30_00_10"), ("SocketC", "Bolt", "it30_00_30"),
    ("SocketI", "Stock", "it30_00_20"), ("SocketB", "Grip", "it30_00_"), ("SocketH", "Barrel jacket", "it30_00_307"), ("SocketN", "Charm", "it30_00_70"),
];

struct Fit {
    gun: &'static str,
    socket: &'static str,
    part: &'static str,
    /// What it changes, and its values when they are known.
    gives: &'static str,
    /// Seen on this weapon in a save. The others follow the same order of codes and the same kind of socket.
    seen: bool,
}

const fn fit(gun: &'static str, socket: &'static str, part: &'static str, gives: &'static str, seen: bool) -> Fit { Fit { gun, socket, part, gives, seen } }

const FITS: [Fit; 33] = [
    fit("it10_00_006", "SocketA", "it30_00_406", "Precision", true), fit("it10_00_006", "SocketE", "it30_00_507", "Power and stability", true), fit("it10_00_006", "SocketG", "it30_00_108", "12, 15 or 18 rounds", true), fit("it10_00_006", "SocketK", "it30_00_109", "Reload speed", true),
    fit("it10_00_000", "SocketE", "it30_00_500", "Power and stability", false), fit("it10_00_000", "SocketG", "it30_00_100", "18, 21 or 24 rounds", false), fit("it10_00_000", "SocketI", "it30_00_200", "Stability, rate of fire, three-round bursts", false),
    fit("it10_00_002", "SocketE", "it30_00_504", "Power", false), fit("it10_00_002", "SocketG", "it30_00_103", "14, 17 or 20 rounds", false),
    fit("it10_01_002", "SocketE", "it30_00_501", "Power", true), fit("it10_01_002", "SocketG", "it30_00_101", "Ammo capacity", true), fit("it10_01_002", "SocketI", "it30_00_201", "Stability", true),
    fit("it10_01_003", "SocketE", "it30_00_505", "Power", true), fit("it10_01_003", "SocketG", "it30_00_104", "8, 9 or 10 rounds, reload speed", false), fit("it10_01_003", "SocketI", "it30_00_204", "Stability", true),
    fit("it10_02_000", "SocketE", "it30_00_506", "Power", true), fit("it10_02_000", "SocketB", "it30_00_205", "Stability", true), fit("it10_02_000", "SocketH", "it30_00_307", "Stability, rate of fire and reload speed", true),
    fit("it10_03_000", "SocketC", "it30_00_306", "Rate of fire", true), fit("it10_03_000", "SocketG", "it30_00_106", "50 or 60 rounds, then more", false), fit("it10_03_000", "SocketK", "it30_00_107", "Reload speed", false),
    fit("it10_03_001", "SocketE", "it30_00_503", "Power", false), fit("it10_03_001", "SocketG", "it30_00_102", "40 or 45 rounds, then more", false), fit("it10_03_001", "SocketI", "it30_00_203", "Stability", false),
    fit("it10_05_000", "SocketA", "it30_00_400", "To aim far away", true), fit("it10_05_000", "SocketE", "it30_00_502", "Power", false), fit("it10_05_000", "SocketI", "it30_00_202", "Stability", false),
    fit("it10_05_001", "SocketA", "it30_00_405", "To aim far away", true), fit("it10_05_001", "SocketC", "it30_00_305", "Power and rate of fire", true), fit("it10_05_001", "SocketG", "it30_00_105", "15 or 20 rounds, then more", false),
    fit("it10_20_001", "SocketB", "it30_00_309", "Durability", true),
    // Sold by the shop too: their socket was never seen, so they are only shown.
    fit("it10_20_001", "", "it30_00_308", "Power", false), fit("it10_00_002", "", "it30_00_301", "Rate of fire", false),
];
const ONLY_SHOP: [(&str, &str); 6] = [("it10_01_000", "it30_00_302"), ("it10_01_000", "it30_00_303"), ("it10_01_000", "it30_00_304"), ("it10_01_000", "it30_00_310"), ("it10_05_000", "it30_00_300"), ("it10_05_000", "it30_00_311")];
const CHARMS: [&str; 6] = ["it30_00_701", "it30_00_702", "it30_00_703", "it30_00_704", "it30_00_705", "it30_00_706"];
/// The weapons a charm was seen on.
const WEARS_CHARM: [&str; 4] = ["it10_00_006", "it10_05_001", "it10_02_000", "it10_01_002"];

/// The sights and the charms are bought once: the shop has no better one.
fn levels_of(socket: &str) -> i64 { if ["SocketA", "SocketN"].contains(&socket) { 1 } else { LEVELS } }
fn part_name(code: &str) -> String { row_by_code(code).map_or_else(|| code.into(), |row| plain(row[1].text())) }

/// What can go on a weapon: (socket, part, what it gives, seen in a save).
fn fits(gun: &str) -> Vec<(&'static str, &'static str, &'static str, bool)> {
    let mut found: Vec<_> = FITS.iter().filter(|fit| fit.gun == gun && !fit.socket.is_empty()).map(|fit| (fit.socket, fit.part, fit.gives, fit.seen)).collect();
    if gun.starts_with("it10_0") && gun != "it10_04_000" && !["it10_00_001", "it10_00_003", "it10_03_003"].contains(&gun) {
        found.extend(CHARMS.iter().map(|charm| ("SocketN", *charm, "Hangs from the weapon", WEARS_CHARM.contains(&gun))));
    }
    found
}

fn on_weapon(board: &Class, line: usize) -> impl Iterator<Item = &Class> {
    board.classes("_PanelAttachments").filter(move |part| part.int("_AttachTargetItemIndex") == line as i64)
}

/// The weapons of one inventory, with the places of their parts.
pub fn weapons(board: &Class, place: &str) -> Vec<Value> {
    let who = owner(&board.text("_UserName"));
    board.classes("_PanelItems").enumerate().filter_map(|(line, item)| {
        let (code, row) = (code_of(item), known(item.int("_ItemIDHash"))?);
        if row.category != "Weapons" { return None }
        let can = fits(code);
        let now: Vec<(String, String, i64)> = on_weapon(board, line).map(|part| (part.text("_AttachTargetSocketName"), part.text("_ItemIDName"), part.int("_Level"))).collect();
        let mut sockets: Vec<Value> = SOCKETS.iter().filter_map(|(socket, name, _)| {
            let on = now.iter().find(|(at, ..)| at == socket);
            let mut parts: Vec<Value> = can.iter().filter(|(at, ..)| at == socket).map(|(_, part, gives, seen)| json!({ "code": part, "name": part_name(part), "gives": gives, "seen": seen })).collect();
            if let Some((_, part, _)) = on.filter(|(_, part, _)| !parts.iter().any(|one| one["code"] == *part)) { parts.push(json!({ "code": part, "name": part_name(part), "gives": "", "seen": true })) }
            (!parts.is_empty()).then(|| json!({ "id": socket, "place": &socket[6..], "name": name, "levels": levels_of(socket), "parts": parts, "now": on.map(|(_, part, level)| json!({ "code": part, "level": level })) }))
        }).collect();
        for (socket, part, level) in now.iter().filter(|(at, ..)| !SOCKETS.iter().any(|(known, ..)| known == at)) {
            sockets.push(json!({ "id": socket, "place": "C", "name": "Part", "levels": LEVELS, "parts": [{ "code": part, "name": part_name(part), "gives": "", "seen": true }], "now": { "code": part, "level": level } }));
        }
        let shop: Vec<String> = FITS.iter().filter(|fit| fit.gun == code && fit.socket.is_empty()).map(|fit| fit.part).chain(ONLY_SHOP.iter().filter(|(gun, _)| *gun == code).map(|(_, part)| *part))
            .filter(|part| !now.iter().any(|(_, on, _)| on == part)).map(part_name).collect();
        let loaded = rounds(item);
        Some(json!({ "ref": format!("{place}:{line}"), "code": code, "name": name_of(item), "who": who, "sockets": sockets, "shop": shop, "rounds": loaded.map(|ammo| ammo.int("_Stock")), "most": number(row.row, 3),
            "ammo": loaded.and_then(|ammo| known(ammo.int("_ItemIDHash"))).map(|ammo| ammo.row[1].clone()) }))
    }).collect()
}

fn hidden_item(code: &str, order: i64) -> Class {
    Class::new("app.Inventory.PanelItemSaveData", vec![
        ("_IsDynamicInternalPanel", boolean(true)), ("_ItemIDHash", unsigned(wide_hash(code) as u32)), ("_Stock", signed(1)), ("_LoadingTypeName", text("None")),
        ("_LoadingItems", classes(Vec::new())), ("_StorageItems", classes(Vec::new())), ("_StoreOrder", signed(order)), ("_Position", cell(0, 0)), ("_RotateTypeName", text("None")), ("_DisplayTypeBits", unsigned(0)),
    ])
}

/// { "<weapon>": { "<socket>": { code, level } or null } }. Answers the hidden items to take away after
/// the other changes, so that no line moves before.
pub fn edit(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<Vec<Value>> {
    let mut leaving = Vec::new();
    for (at, sockets) in each(changes, "workshop") {
        let (place, line) = at_ref(at)?;
        let board = board_mut(save, place)?;
        let (code, gun) = board.classes("_PanelItems").nth(line).map(|item| (code_of(item), name_of(item))).ok_or_else(|| Error::new("This item is no longer in the inventory."))?;
        for (socket, wanted) in sockets.as_object().into_iter().flatten() {
            let now = on_weapon(board, line).find(|part| part.text("_AttachTargetSocketName") == *socket).map(|part| (part.int("_ItemIndex"), part.text("_ItemIDName"), part.int("_Level")));
            let part = wanted["code"].text();
            if part.is_empty() {
                if let Some((index, old, _)) = now {
                    leaving.push(json!(format!("{place}:{index}")));
                    done.push(format!("{gun}: {} taken off", part_name(&old)));
                }
                continue;
            }
            let same = now.as_ref().is_some_and(|(_, old, _)| old == part);
            if !same && !fits(code).iter().any(|(at, one, ..)| at == socket && *one == part) { bail!("{} does not go on {gun}.", part_name(part)) }
            let level = clamp(&wanted["level"], 1, levels_of(socket).max(now.as_ref().map_or(1, |(.., level)| *level)), "Level")?;
            if same {
                if let Some(part) = board.classes_mut("_PanelAttachments").find(|part| part.int("_AttachTargetItemIndex") == line as i64 && part.text("_AttachTargetSocketName") == *socket) { part.set("_Level", level) }
            } else {
                if let Some((index, ..)) = now {
                    leaving.push(json!(format!("{place}:{index}")));
                    if let Some(parts) = board.list_mut("_PanelAttachments") { parts.retain(|part| part.class().is_none_or(|part| part.int("_ItemIndex") != index)) }
                }
                let order = board.classes("_PanelItems").map(|item| item.int("_StoreOrder") + 1).max().unwrap_or(0);
                let items = board.list_mut("_PanelItems").ok_or_else(|| Error::new("This inventory is empty."))?;
                let index = items.len() as i64;
                items.push(Data::Class(hidden_item(part, order)));
                let line = Class::new("app.Inventory.PanelAttachmentSaveData", vec![
                    ("_ItemIndex", signed(index)), ("_AttachTargetItemIndex", signed(line as i64)), ("_AttachTargetSocketName", text(socket)), ("_ItemIDName", text(part)), ("_Level", signed(level)),
                ]);
                match board.list_mut("_PanelAttachments") {
                    Some(parts) => parts.push(Data::Class(line)),
                    None => bail!("This save has no list of weapon parts yet."),
                }
            }
            done.push(format!("{gun}: {}{}", part_name(part), ["", "", " +", " ★"][(level as usize).min(3)]));
        }
    }
    Ok(leaving)
}
