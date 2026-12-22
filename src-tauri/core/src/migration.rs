//! First launch: bring the settings, names, pairings and, on request, the
//! library of the official GarlicTransfer.
use crate::error::Result;
use crate::files;
use crate::js::Js;
use crate::{bail, pairings};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const MARKER: &str = "library-migration.json";

fn small_file(path: &Path) -> bool {
    files::is_file(path) && files::stat(path).is_some_and(|stat| stat.len() <= 1024 * 1024)
}

/// The settings without the GarlicSaves key, saves folders moved to ours.
fn config_without_key(text: &str, moved: Option<(&Path, &Path)>) -> String {
    let mut kept = Vec::new();
    for line in text.lines() {
        let (key, value) = line.split_once('=').map_or(("", ""), |(key, value)| (key.trim(), value.trim()));
        if ["workerKey", "workerKeyRevision", "installationId", "authorizedUser", "uiLayout"].contains(&key) {
            continue;
        }
        if let (true, Some((from, to)), false) = (["output", "assets", "metadata"].contains(&key), moved, value.is_empty()) {
            if let Ok(relative) = files::resolve(value).strip_prefix(files::resolve(from)) {
                kept.push(format!("{key}={}", files::text(files::resolve(to.join(relative)))));
                continue;
            }
        }
        kept.push(line.to_string());
    }
    format!("{}\n", kept.join("\n").trim_end_matches('\n'))
}

pub fn import_upstream(data: &Path, official: &[PathBuf], moved: Option<(&Path, &Path)>) -> Result<Option<Value>> {
    let (marker, config) = (data.join("upstream-import.json"), data.join("config.ini"));
    if marker.exists() || config.exists() {
        return Ok(None);
    }
    let Some(source) = official.iter().find(|folder| files::resolve(folder) != files::resolve(data) && small_file(&folder.join("config.ini"))) else {
        return Ok(None);
    };
    files::make_folder(data)?;
    files::write_private(&config, config_without_key(&files::read_text(source.join("config.ini"))?, moved).as_bytes())?;
    let (accounts, target) = (source.join("account-list.json"), data.join("account-list.json"));
    let accounts_kept = small_file(&accounts) && !target.exists() && files::json(&accounts).is_ok()
        && files::copy_new(&accounts, &target).is_ok();
    let pairings = pairings::copy_missing(&source.join("pairings"), &data.join("pairings"))?;
    let result = json!({ "importedAt": files::iso_now(), "from": files::text(source), "config": true, "accounts": accounts_kept, "pairings": pairings });
    std::fs::write(marker, format!("{}\n", serde_json::to_string_pretty(&result)?))?;
    Ok(Some(result))
}

fn library_size(folder: &Path, total: &mut (u64, u64)) {
    for entry in files::entries(folder).unwrap_or_default() {
        if total.0 >= 200_000 {
            return;
        }
        if entry.folder {
            library_size(&entry.path, total);
        } else if entry.file {
            total.0 += 1;
            total.1 += files::stat(&entry.path).map_or(0, |stat| stat.len());
        }
    }
}

pub fn status(legacy: Option<&Path>, current: &Path, data: &Path) -> Value {
    let decided = files::json(data.join(MARKER)).unwrap_or_default();
    let mut result = json!({ "available": false, "legacyRoot": legacy.map(files::text).unwrap_or_default(),
        "currentRoot": files::text(current), "decision": decided.key("decision").string() });
    let Some(legacy) = legacy else { return result };
    if decided.is_object() || files::resolve(legacy) == files::resolve(current) || !files::is_folder(legacy) {
        return result;
    }
    let mut total = (0, 0);
    library_size(legacy, &mut total);
    if total.0 > 0 {
        result["available"] = true.into();
        result["files"] = total.0.into();
        result["bytes"] = total.1.into();
    }
    result
}

pub fn remember(data: &Path, decision: Value) -> Result<()> {
    files::make_folder(data)?;
    let decision = crate::js::merge(&decision, json!({ "at": files::iso_now() }));
    Ok(std::fs::write(data.join(MARKER), format!("{}\n", serde_json::to_string_pretty(&decision)?))?)
}

/// Copies what is missing, never over an existing file.
pub fn copy_library(legacy: Option<&Path>, current: &Path, data: &Path, progress: impl Fn(u64)) -> Result {
    let Some(from) = legacy.filter(|folder| files::is_folder(folder)).map(files::resolve) else {
        bail!("The GarlicTransfer library folder was not found.");
    };
    let to = files::resolve(current);
    if to.starts_with(&from) {
        bail!("Choose a save storage folder outside the GarlicTransfer library.");
    }
    let (mut copied, mut skipped) = (0, 0);
    let mut pending = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        files::make_folder(to.join(&relative))?;
        for entry in files::entries(from.join(&relative))? {
            let child = relative.join(&entry.name);
            if entry.folder {
                pending.push(child);
            } else if entry.file {
                let target = to.join(&child);
                if target.exists() {
                    skipped += 1;
                    continue;
                }
                std::fs::copy(&entry.path, &target)?;
                if let Ok(time) = std::fs::metadata(&entry.path).and_then(|stat| stat.modified()) {
                    let _ = std::fs::File::options().write(true).open(&target).and_then(|file| file.set_modified(time));
                }
                copied += 1;
                if copied % 25 == 0 {
                    progress(copied);
                }
            }
        }
    }
    remember(data, json!({ "decision": "copied", "from": files::text(&from), "to": files::text(&to), "copied": copied, "skipped": skipped }))?;
    Ok(json!({ "copied": copied, "skipped": skipped }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_the_official_app_once() {
        let root = files::temporary_folder(&std::env::temp_dir(), "gte-import-").unwrap();
        let (official, data) = (root.join("garlic-transfer"), root.join("data"));
        let (old, new) = (root.join("GarlicTransfer"), root.join("GarlicTransferEnhanced"));
        std::fs::create_dir_all(&official).unwrap();
        std::fs::write(official.join("config.ini"), format!("oracleHost=192.168.1.20\nworkerKey=secret\nuiLayout=x\noutput={}\n",
            files::text(old.join("in")))).unwrap();
        let result = import_upstream(&data, std::slice::from_ref(&official), Some((&old, &new))).unwrap().unwrap();
        assert_eq!(result["config"], true);
        assert_eq!(files::read_text(data.join("config.ini")).unwrap(),
            format!("oracleHost=192.168.1.20\noutput={}\n", files::text(new.join("in"))));
        assert!(import_upstream(&data, &[official], None).unwrap().is_none());
        std::fs::create_dir_all(old.join("Saves")).unwrap();
        std::fs::write(old.join("Saves/a"), "1").unwrap();
        assert_eq!(status(Some(&old), &new, &data)["files"], 1);
        assert_eq!(copy_library(Some(&old), &new, &data, |_| {}).unwrap(), json!({ "copied": 1, "skipped": 0 }));
        assert_eq!(status(Some(&old), &new, &data)["decision"], "copied");
        assert!(copy_library(Some(&old), &old.join("Saves"), &data, |_| {}).is_err());
        files::remove_tree(&root).unwrap();
    }
}
