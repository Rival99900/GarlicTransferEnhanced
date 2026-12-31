//! Dying Light (save_coop_0.sav), Dying Light 2 (save_main_0.sav) and The Beast
//! (save_ft_0.sav). The PC compresses its saves, the consoles do not.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::{bail, files};
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub mod one;
mod sgd;
pub mod two;
#[cfg(test)]
mod tests;

const GZIP: [u8; 3] = [0x1F, 0x8B, 8];
/// No save of these games comes near this.
const LARGEST: u64 = 64 << 20;

fn odd() -> Error { Error::new("This save has a value this editor does not know: nothing can be changed safely.") }

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    ["save_coop_", "save_btz_", "save_main_", "save_ft_"].iter().any(|start| name.strip_prefix(start).and_then(|rest| rest.strip_suffix(".sav")).is_some_and(|slot| slot.parse::<u32>().is_ok()))
}

/// The content of a save, and whether its file is compressed.
fn load(path: &Path) -> Result<(PathBuf, Vec<u8>, bool)> {
    let file = file_of(path, &is_save, "No save_main_0.sav or save_coop_0.sav here: choose the decrypted save folder of the game.")?;
    let data = files::read(&file)?;
    let packed = data.starts_with(&GZIP);
    let data = if packed {
        let mut out = Vec::new();
        GzDecoder::new(&data[..]).take(LARGEST).read_to_end(&mut out).map_err(|_| odd())?;
        out
    } else { data };
    if !data.starts_with(&[0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0]) { bail!("This is not a decrypted save of Dying Light.") }
    Ok((file, data, packed))
}

fn store(data: &[u8], packed: bool) -> Result<Vec<u8>> {
    if !packed { return Ok(data.to_vec()) }
    let mut out = GzEncoder::new(Vec::new(), Compression::default());
    out.write_all(data).and_then(|()| out.finish()).map_err(|_| odd())
}

/// "save_main_0.sav" is "Slot 1".
fn slot(file: &str) -> String {
    file.trim_end_matches(".sav").rsplit('_').next().and_then(|slot| slot.parse::<u32>().ok()).map(|slot| format!("Slot {}", slot + 1)).unwrap_or_default()
}

/// "height_jump" is "Height jump".
fn title(name: &str) -> String {
    let mut out = String::new();
    for letter in name.trim_end_matches("_skill").chars() {
        if letter == '_' { out.push(' ') } else {
            if letter.is_ascii_uppercase() && out.chars().last().is_some_and(|last| last.is_ascii_lowercase()) { out.push(' ') }
            out.push(if out.is_empty() { letter.to_ascii_uppercase() } else { letter });
        }
    }
    out
}
