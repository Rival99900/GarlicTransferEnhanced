//! Need for Speed: Rivals and Hot Pursuit Remastered can be edited.
//!
//! Payback, Heat and Unbound (files that start with NFSS) are encrypted with a
//! key that only the game holds, and that nobody published: these three pages
//! say it, and never touch the save.
pub mod hot_pursuit;
pub mod rivals;

use super::common::*;
use super::resident_evil_classics::{finish, tick_all};
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const SEALED: &[u8] = b"NFSS";

/// The first file of the folder that holds what the game writes.
fn search(path: &Path, fits: impl Fn(&[u8]) -> bool) -> Result<Option<(PathBuf, Vec<u8>)>> {
    let names = if files::is_file(path) { vec![path.to_path_buf()] } else { files::entries(path)?.into_iter().filter(|entry| entry.file).map(|entry| entry.path).collect() };
    for file in names {
        let data = files::read(&file)?;
        if fits(&data) { return Ok(Some((file, data))) }
    }
    Ok(None)
}

pub fn locked(path: &Path) -> Result {
    if search(path, |data| data.starts_with(SEALED))?.is_none() { bail!("This is not the progress of this Need for Speed: choose its decrypted save (sce_sdmemory, or savegame).") }
    bail!("The game encrypts this save a second time, with a key that nobody has published yet. It cannot be edited for now, and it was not changed.")
}

pub fn never(path: &Path, _: &Value) -> Result { locked(path) }

pub fn catalog() -> Value { json!({}) }
