//! Marvel's Spider-Man (Remastered too), Miles Morales and Spider-Man 2.
//!
//! GarlicTransfer Enhanced's own editor. Nobody had published these saves: the
//! file is a "1TAD" (see dat1.rs). Spider-Man 2 keeps everything in named
//! trees; the first two games keep the inventory in a list of their own (see
//! first.rs). The names of the suits were found from the numbers the games
//! give to their files, with the format published by Tkachov (GPL-3.0).
mod dat1;
mod first;
pub mod two;

pub use first::{miles, one};

use super::common::Table;
use super::simple::table;
use crate::js::{list, Js};
use dat1::asset;
use serde_json::{json, Value};
use std::sync::OnceLock;

const PLENTY: i64 = 9_999;

pub fn is_save(name: &str) -> bool { ["game.save", "i20-s.save", "i31-s.save"].contains(&name) }

fn names() -> &'static Table {
    static NAMES: OnceLock<Table> = OnceLock::new();
    NAMES.get_or_init(|| table("spider-man"))
}

fn number(row: &Value) -> u64 { u64::from_str_radix(row.text(), 16).unwrap_or(0) }

/// The things of a game: (number, the rest of its line)
fn known(game: &str, kind: &str) -> impl Iterator<Item = (u64, &'static Value)> {
    list(&names().0[game][kind]).iter().map(|row| (number(&row[0]), row))
}

/// Where a skill is written: (inventory, how many)
fn places(row: &Value) -> impl Iterator<Item = (usize, u32)> + '_ {
    list(&row[1]).iter().map(|place| (place[0].as_u64().unwrap_or(0) as usize, place[1].as_u64().unwrap_or(1) as u32))
}

/// An identity for a new thing, always the same for one thing of one inventory.
fn identity(thing: u64, inventory: usize) -> u64 { asset(&format!("garlic/{inventory}/{thing:016x}")) }

pub fn catalog() -> Value { json!({}) }
