//! Small features of GarlicTransfer Enhanced: external saves and their keys,
//! the check of the saves folder, the daily copies, the settings file.
use crate::error::{Error, Result};
use crate::files;
use crate::js::{list, Js};
use crate::layout::{console_profile, SAVES};
use crate::bail;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

// ---- External saves ----

/// The .bin key of a save, or the save of a key.
fn companions(name: &str) -> Vec<String> {
    let lower = name.to_lowercase();
    if lower.ends_with(".bin") {
        let base = &name[..name.len() - 4];
        return vec![base.into(), format!("sdimg_{base}")];
    }
    let mut names = vec![format!("{name}.bin")];
    if lower.starts_with("sdimg_") {
        names.push(format!("{}.bin", &name[6..]));
    }
    names
}

/// The chosen files, plus the key (or the save) next to each of them.
pub fn paired_files(selected: &[PathBuf]) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut add = |path: PathBuf| {
        let name = files::name_of(&path).to_lowercase();
        if !found.iter().any(|known| files::name_of(known).to_lowercase() == name) {
            found.push(path);
        }
    };
    for file in selected.iter().filter(|file| file.is_absolute()) {
        add(file.clone());
        let siblings = file.parent().and_then(|folder| files::entries(folder).ok()).unwrap_or_default();
        for wanted in companions(&files::name_of(file)) {
            if let Some(sibling) = siblings.iter().find(|entry| entry.name.to_lowercase() == wanted.to_lowercase() && entry.path.is_file()) {
                add(sibling.path.clone());
            }
        }
    }
    found
}

/// One file stays where it is; a save with its key goes to one folder.
pub fn stage_external(selected: &[PathBuf], output: &str) -> Result<Option<PathBuf>> {
    static TITLE: OnceLock<regex::Regex> = OnceLock::new();
    let chosen = paired_files(selected);
    if chosen.len() < 2 {
        return Ok(chosen.into_iter().next());
    }
    if output.trim().is_empty() {
        bail!("Choose a saves folder in Settings first.");
    }
    let title = chosen.iter().find_map(|file| TITLE.get_or_init(|| regex::Regex::new(r"(?:PPSA|CUSA)\d{5}").unwrap())
        .find(&files::text(file).to_uppercase()).map(|found| format!("-{}", found.as_str())));
    let save = chosen.iter().find(|file| !files::name_of(file).to_lowercase().ends_with(".bin")).unwrap_or(&chosen[0]);
    let name = format!("external-files-{}{}", files::now(), title.unwrap_or_default());
    let folder = crate::layout::other_data(Path::new(output), &name).join(files::name_of(save));
    files::make_folder(&folder)?;
    for file in &chosen {
        std::fs::copy(file, folder.join(files::name_of(file)))?;
    }
    Ok(Some(folder))
}

/// Names and sizes of an external save, for the Upload page.
pub fn external_info(image: &str) -> Value {
    if image.trim().is_empty() {
        return Value::Null;
    }
    let target = files::resolve(image);
    let Ok(stat) = std::fs::metadata(&target) else { return Value::Null };
    let paths: Vec<PathBuf> = if stat.is_dir() {
        files::entries(&target).unwrap_or_default().into_iter().filter(|entry| entry.file).take(500).map(|entry| entry.path).collect()
    } else {
        vec![target]
    };
    let mut found: Vec<(String, u64, f64)> = paths.iter().filter_map(|path| {
        std::fs::metadata(path).ok().filter(|stat| stat.is_file()).map(|stat| (files::name_of(path), stat.len(), files::modified(&stat)))
    }).collect();
    found.sort_by(|a, b| crate::js::locale_cmp(&a.0, &b.0));
    json!({ "bytes": found.iter().map(|file| file.1).sum::<u64>(),
        "files": found.iter().map(|(file, size, time)| json!({ "file": file, "size": size, "modifiedAt": time })).collect::<Vec<_>>() })
}

/// "save", "folder" or "zip", for an item dropped on the Upload page.
pub fn dropped_item(path: &str) -> Result<&'static str> {
    let not_local = "Drop a save file, save folder or save ZIP from your file manager.";
    if path.trim().is_empty() || !Path::new(path).is_absolute() {
        bail!("{not_local}");
    }
    let Ok(stat) = std::fs::metadata(path) else { bail!("The dropped item no longer exists.") };
    match stat.is_dir() {
        true => Ok("folder"),
        false if !stat.is_file() => bail!("{not_local}"),
        false if path.to_lowercase().ends_with(".zip") => Ok("zip"),
        false => Ok("save"),
    }
}

// ---- Is this the right saves folder? ----

fn count_saves(folder: &Path, depth: usize, count: &mut u32) {
    if depth > 4 {
        return;
    }
    for entry in files::entries(folder).unwrap_or_default() {
        if *count >= 1000 {
            return;
        }
        if !entry.link && entry.name.to_lowercase().starts_with("sdimg_") {
            *count += 1;
        } else if entry.folder {
            count_saves(&entry.path, depth + 1, count);
        }
    }
}

fn describe(root: &str, host: &Value) -> Value {
    let clean = root.trim();
    let exists = !clean.is_empty() && Path::new(clean).is_dir();
    let mut saves = 0;
    if exists {
        count_saves(&Path::new(clean).join(SAVES), 1, &mut saves);
    }
    let manifest = exists && console_profile(Path::new(clean), host).is_ok_and(|profile| profile.join("manifest.json").exists());
    json!({ "path": clean, "exists": exists, "saves": saves, "manifest": manifest })
}

pub fn check_saves_folder(root: &str, host: &Value, places: &[PathBuf]) -> Value {
    let mut current = describe(root, host);
    let same = |a: &str, b: &str| files::text(files::resolve(a)).to_lowercase() == files::text(files::resolve(b)).to_lowercase();
    let mut candidates: Vec<Value> = Vec::new();
    for place in places.iter().map(files::text) {
        if same(&place, current["path"].text()) || candidates.iter().any(|known| known["path"] == place) {
            continue;
        }
        let found = describe(&place, host);
        if found["exists"] == true && (found["saves"] != 0 || found["manifest"] == true) {
            candidates.push(found);
        }
    }
    candidates.sort_by_key(|item| std::cmp::Reverse((item["manifest"] == true, item["saves"].as_u64())));
    current["ready"] = (current["exists"] == true && (current["manifest"] == true || current["saves"] != 0)).into();
    current["candidates"] = candidates.into();
    current
}

// ---- Copies kept before the daily automatic backup ----

pub fn auto_backup(request: &Value) -> Result {
    let (root, host) = (request.key("root").text(), request.key("hostId"));
    if root.is_empty() || !crate::console::valid_id(host) {
        bail!("Choose a saves folder and a discovered PS5 first.");
    }
    let base = Path::new(root).join("Auto backups").join(host.text().to_uppercase());
    let target = base.join(chrono::Local::now().format("%Y-%m-%d %H-%M").to_string());
    let mut copied: Vec<String> = Vec::new();
    for user in list(request.key("users")).iter().map(|user| user.string().to_lowercase()) {
        let source = Path::new(root).join(SAVES).join(&user);
        if files::hex_name(&user, 8) && !copied.contains(&user) && files::is_folder(&source) {
            copy_folder(&source, &target.join(SAVES).join(&user))?;
            copied.push(user);
        }
    }
    let dated = |name: &str| name.len() == 16 && name.bytes().enumerate().all(|(index, byte)| match index {
        4 | 7 | 13 => byte == b'-',
        10 => byte == b' ',
        _ => byte.is_ascii_digit(),
    });
    let kept: Vec<PathBuf> = files::entries(&base).unwrap_or_default().into_iter().filter(|entry| entry.folder && dated(&entry.name)).map(|entry| entry.path).collect();
    for old in &kept[..kept.len().saturating_sub(3)] {
        files::remove_tree(old)?;
    }
    Ok(if copied.is_empty() { Value::Null } else { json!({ "folder": files::text(target), "users": copied }) })
}

pub fn copy_folder(from: &Path, to: &Path) -> Result<()> {
    files::make_folder(to)?;
    for entry in files::entries(from)? {
        let target = to.join(&entry.name);
        if entry.folder {
            copy_folder(&entry.path, &target)?;
        } else if entry.file {
            std::fs::copy(&entry.path, target)?;
        }
    }
    Ok(())
}

// ---- Settings file (export and import) ----

const FORMAT: &str = "GarlicTransferEnhanced-settings";
const KEPT: [&str; 15] = ["useRemoteOracle", "serverUrl", "proxyUrl", "oracleHost", "oraclePort", "hardware", "sourcePort", "dataPort",
    "discoveryPort", "rememberPairing", "uploadDisplayName", "uiLayout", "jbFirmwareLimit", "uiLanguage", "youtubeMode"];

fn fits(value: &Value, limit: usize, pattern: &'static str) -> bool {
    value.as_str().is_some_and(|text| text.encode_utf16().count() <= limit && regex::Regex::new(pattern).unwrap().is_match(text))
}

fn valid(name: &str, value: &Value) -> bool {
    match name {
        "useRemoteOracle" | "rememberPairing" | "youtubeMode" => value.is_boolean(),
        "serverUrl" => fits(value, 200, r"(?i)^https://[^\s/?#]+(?:/\S*)?$"),
        "proxyUrl" => fits(value, 200, r"(?i)^(?:|(?:https?|socks5?)://\S+)$"),
        "oracleHost" => fits(value, 100, r"(?i)^[0-9a-z.:\[\]%-]*$"),
        "oraclePort" | "sourcePort" | "dataPort" | "discoveryPort" => (1.0..65536.0).contains(&value.number()) && value.number().fract() == 0.0,
        "hardware" => [0.0, 1.0, 2.0, 3.0].contains(&value.number()),
        "uploadDisplayName" => fits(value, 64, r"^[^\x00-\x1f\x7f]*$"),
        "uiLayout" => fits(value, 64, r"^[a-z][a-z0-9-]{0,63}$"),
        "jbFirmwareLimit" => fits(value, 10, r"^\d{1,2}\.\d{2}$"),
        "uiLanguage" => fits(value, 16, r"^(?:[a-z]{2,3}(?:-[A-Za-z]{2,4})?|auto)$"),
        _ => false,
    }
}

fn preferences(value: &Value) -> Map<String, Value> {
    static NAME: OnceLock<regex::Regex> = OnceLock::new();
    let name = NAME.get_or_init(|| regex::Regex::new(r"(?i)^gte\.(?:autoDiscover|log\.details|log\.filter|consoleLabels|guide\.[a-z0-9.-]+)$").unwrap());
    value.as_object().into_iter().flatten().filter(|(key, value)| name.is_match(key)
        && value.as_str().is_some_and(|text| text.len() <= if *key == "gte.consoleLabels" { 8000 } else { 200 }))
        .map(|(key, value)| (key.clone(), value.clone())).collect()
}

fn accounts(value: &Value) -> Vec<Value> {
    list(value).iter().filter(|account| files::hex_name(account.key("id").text(), 16)).map(|account| {
        let name: String = account.key("name").string().chars().filter(|c| !c.is_control()).collect();
        json!({ "id": account["id"].text().to_lowercase(), "name": crate::js::cut(name.trim(), 64) })
    }).collect()
}

pub fn build_settings_file(settings: &Value, names: &Value, chosen: &Value, version: &str) -> Value {
    let kept: Map<String, Value> = KEPT.iter().chain(&["output", "assets"])
        .filter_map(|name| settings.get(*name).map(|value| (name.to_string(), value.clone()))).collect();
    json!({ "format": FORMAT, "version": 1, "appVersion": version, "created": files::iso_now(), "settings": kept,
        "accounts": accounts(names), "preferences": preferences(chosen) })
}

pub fn read_settings_file(text: &str) -> Result {
    let wrong = || Error::new("This file is not a GarlicTransfer Enhanced settings file.");
    if text.len() > 256 * 1024 {
        return Err(wrong());
    }
    let data: Value = serde_json::from_str(text).map_err(|_| wrong())?;
    if data.key("format") != FORMAT || !data.key("settings").is_object() {
        return Err(wrong());
    }
    if data.key("version") != 1 {
        bail!("This settings file comes from a newer version of the app. Update the app first.");
    }
    let mut settings: Map<String, Value> = KEPT.iter().filter_map(|name| data["settings"].get(*name).filter(|value| valid(name, value))
        .map(|value| (name.to_string(), value.clone()))).collect();
    let mut skipped: Vec<&str> = Vec::new();
    for name in ["output", "assets"] {
        let path = data["settings"].key(name).text();
        if Path::new(path).is_dir() {
            settings.insert(name.into(), path.into());
        } else if !path.trim().is_empty() && !skipped.contains(&path) {
            skipped.push(path);
        }
    }
    Ok(json!({ "settings": settings, "accounts": accounts(data.key("accounts")), "preferences": preferences(data.key("preferences")), "skippedPaths": skipped }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_a_save_with_its_key() {
        let folder = files::temporary_folder(&std::env::temp_dir(), "gte-external-").unwrap();
        let source = folder.join("CUSA00207");
        std::fs::create_dir_all(&source).unwrap();
        for name in ["sdimg_SAVE", "SAVE.bin", "other"] {
            std::fs::write(source.join(name), name).unwrap();
        }
        assert_eq!(paired_files(&[source.join("SAVE.bin")]), [source.join("SAVE.bin"), source.join("sdimg_SAVE")]);
        assert_eq!(stage_external(&[source.join("other")], "").unwrap(), Some(source.join("other")));
        assert!(stage_external(&[source.join("SAVE.bin")], "").is_err());
        let staged = stage_external(&[source.join("SAVE.bin")], &files::text(folder.join("lib"))).unwrap().unwrap();
        assert!(files::text(&staged).contains("-CUSA00207") && staged.ends_with("sdimg_SAVE"));
        assert_eq!(external_info(&files::text(&staged))["bytes"], 18);
        assert_eq!(dropped_item(&files::text(&source)).unwrap(), "folder");
        files::remove_tree(&folder).unwrap();
    }

    #[test]
    fn keeps_three_daily_copies() {
        let root = files::temporary_folder(&std::env::temp_dir(), "gte-daily-").unwrap();
        let base = root.join("Auto backups").join("0123456789AB");
        for name in ["2026-01-01 10-00", "2026-01-02 10-00", "2026-01-03 10-00", "mine"] {
            std::fs::create_dir_all(base.join(name)).unwrap();
        }
        std::fs::create_dir_all(root.join(SAVES).join("10000000")).unwrap();
        std::fs::write(root.join(SAVES).join("10000000/a"), "1").unwrap();
        let result = auto_backup(&json!({ "root": files::text(&root), "hostId": "0123456789ab", "users": ["10000000", "nope"] })).unwrap();
        assert_eq!(result["users"], json!(["10000000"]));
        assert_eq!(files::entries(&base).unwrap().len(), 4);
        assert!(!base.join("2026-01-01 10-00").exists() && base.join("mine").exists());
        files::remove_tree(&root).unwrap();
    }

    #[test]
    fn never_exports_the_key() {
        let settings = json!({ "workerKey": "secret", "serverUrl": "https://garlicsaves.com", "uiLanguage": "fr", "oraclePort": 9022, "output": "/nowhere" });
        let file = build_settings_file(&settings, &json!([{ "id": "0011223344556677", "name": "A" }, { "id": "x" }]), &json!({ "gte.autoDiscover": "1", "other": "1" }), "1");
        assert!(!file.to_string().contains("secret"));
        let read = read_settings_file(&file.to_string()).unwrap();
        assert_eq!(read["settings"], json!({ "serverUrl": "https://garlicsaves.com", "oraclePort": 9022, "uiLanguage": "fr" }));
        assert_eq!((&read["skippedPaths"], &read["preferences"]), (&json!(["/nowhere"]), &json!({ "gte.autoDiscover": "1" })));
        assert!(read_settings_file("{}").is_err());
    }
}
