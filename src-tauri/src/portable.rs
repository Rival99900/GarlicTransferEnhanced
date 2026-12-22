//! The portable exe carries its files (Python backend, skins...) and unpacks
//! them once for each version, in %LOCALAPPDATA%\GarlicTransferEnhanced-portable.
use gte_core::files;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

static FILES: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../dist/resources.zip"));
const READY: &str = "ready";

pub fn unpack() -> Option<PathBuf> {
    // Updates replace this file (see gte_core::updates).
    if let Ok(exe) = std::env::current_exe() {
        std::env::set_var("PORTABLE_EXECUTABLE_FILE", exe);
    }
    let base = std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("GarlicTransferEnhanced-portable");
    let name = format!("{}-{}", env!("CARGO_PKG_VERSION"), &files::sha256(FILES)[..12]);
    let folder = base.join(&name);
    if !folder.join(READY).is_file() {
        let _ = files::remove_tree(&folder);
        if let Err(error) = extract(&folder) {
            eprintln!("Could not unpack the files of the app: {error}");
            return None;
        }
    }
    // The files of the versions before this one.
    std::thread::spawn(move || {
        for old in files::entries(&base).unwrap_or_default().iter().filter(|entry| entry.folder && entry.name != name) {
            let _ = files::remove_tree(&old.path);
        }
    });
    Some(folder)
}

fn extract(folder: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(FILES))?;
    let mut data = Vec::new();
    for index in 0..archive.len() {
        let mut file = archive.by_index(index)?;
        let Some(name) = file.enclosed_name().filter(|_| file.is_file()) else { continue };
        let target = folder.join(name);
        std::fs::create_dir_all(target.parent().unwrap_or(folder))?;
        data.clear();
        file.read_to_end(&mut data)?;
        std::fs::write(target, &data)?;
    }
    Ok(std::fs::write(folder.join(READY), "")?)
}
