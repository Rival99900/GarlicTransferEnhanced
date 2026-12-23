//! The Save Editor page: one module for each game, a backup before each edit
//! (<data>/save-editor/backups/<editor>/<time>/), and a log of its own
//! (<data>/logs/save-editor.log) that the bug report can include.
//!
//! The editors read decrypted PS4/PS5 saves only (the files GarlicSaves or a
//! jailbroken PS5 writes in a decrypted workspace), and never use the network.
mod common;
mod des;
mod ds1;
mod ds2;
mod ds3;
mod er;
mod gvas;
mod lop;
mod nr;

use crate::app::{path_of, unknown, App};
use crate::error::{Error, Result};
use crate::host::Pick;
use crate::js::{cut, list, merge, Js};
use crate::{bail, files};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const LOG_LIMIT: u64 = 512 * 1024;
const FIND_DEPTH: usize = 4;

struct Editor { id: &'static str, inspect: fn(&Path) -> Result, apply: fn(&Path, &Value) -> Result, catalog: fn() -> Value }

const EDITORS: [Editor; 7] = [
    Editor { id: "demons-souls", inspect: des::inspect, apply: des::apply, catalog: des::catalog },
    Editor { id: "dark-souls-1", inspect: ds1::inspect, apply: ds1::apply, catalog: ds1::catalog },
    Editor { id: "dark-souls-2", inspect: ds2::inspect, apply: ds2::apply, catalog: ds2::catalog },
    Editor { id: "dark-souls-3", inspect: ds3::inspect, apply: ds3::apply, catalog: ds3::catalog },
    Editor { id: "elden-ring", inspect: er::inspect, apply: er::apply, catalog: er::catalog },
    Editor { id: "nightreign", inspect: nr::inspect, apply: nr::apply, catalog: nr::catalog },
    Editor { id: "lies-of-p", inspect: lop::inspect, apply: lop::apply, catalog: lop::catalog },
];

fn editor(id: &str) -> Result<&'static Editor> {
    EDITORS.iter().find(|editor| editor.id == id).ok_or_else(|| Error::new("Unknown save editor."))
}

/// The games and their editors, as the page shows them.
pub fn editors() -> &'static Value {
    static LIST: OnceLock<Value> = OnceLock::new();
    LIST.get_or_init(|| serde_json::from_str(include_str!("../../data/save-editors/editors.json")).expect("the list of the editors is valid"))
}

pub fn inspect(id: &str, target: &Path) -> Result {
    (editor(id)?.inspect)(target)
}

/// {"written": every file, "putBack": the files that go back to the console
/// together, "changes": what changed}
pub fn apply(id: &str, target: &Path, changes: &Value) -> Result {
    let result = (editor(id)?.apply)(target, changes)?;
    let together: Vec<&Value> = list(&result["written"]).iter().filter(|name| !name.text().to_lowercase().starts_with("backup")).collect();
    Ok(merge(&result, json!({ "putBack": together })))
}

pub fn catalog(id: &str) -> Result {
    Ok((editor(id)?.catalog)())
}

/// Dark Souls (userdata), Elden Ring and Nightreign (memory.dat), Lies of P
/// (ue4savegame.ps4.sav, .dpx.sav), Demon's Souls (USR-DATA).
fn save_file(name: &str) -> bool {
    let name = name.to_lowercase();
    common::userdata_number(&name).is_some() || name == "memory.dat" || name == "usr-data" || name.starts_with("ue4savegame.") && name.ends_with(".sav") && name.len() > 16
}

fn backup_file(name: &str) -> bool {
    name.to_lowercase().strip_prefix("backup").is_some_and(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
}

/// The files an edit may write. A userdata file opens its whole folder, so the
/// files around it count too; a renamed file is alone.
fn files_of(target: &Path) -> Result<Vec<PathBuf>> {
    if files::is_file(target) && common::userdata_number(&files::name_of(target)).is_none() {
        return Ok(vec![target.into()]);
    }
    let folder = if files::is_file(target) { target.parent().unwrap_or(target) } else { target };
    Ok(files::entries(folder)?.into_iter().filter(|entry| entry.file && (save_file(&entry.name) || backup_file(&entry.name))).map(|entry| entry.path).collect())
}

/// In a decrypted workspace, the folder that holds the game's save files (the
/// workspace itself, or a folder a few levels down).
fn find_save_folder(root: &Path) -> Option<PathBuf> {
    let mut level = vec![root.to_path_buf()];
    for _ in 0..=FIND_DEPTH {
        let mut next = Vec::new();
        for folder in level {
            let Ok(entries) = files::entries(&folder) else { continue };
            if entries.iter().any(|entry| entry.file && save_file(&entry.name)) {
                return Some(folder);
            }
            next.extend(entries.into_iter().filter(|entry| entry.folder).map(|entry| entry.path));
        }
        level = next;
    }
    None
}

impl App {
    fn editor_log(&self) -> PathBuf {
        self.places.data.join("logs").join("save-editor.log")
    }

    /// The log never stops an edit.
    fn editor_note(&self, line: &str) {
        let file = self.editor_log();
        let _ = files::make_folder(file.parent().unwrap());
        if files::stat(&file).is_some_and(|stat| stat.len() > LOG_LIMIT) {
            let _ = std::fs::rename(&file, file.with_extension("log.1"));
        }
        if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
            let _ = writeln!(log, "{} {line}", files::iso_now());
        }
    }

    pub(crate) fn save_editors_log(&self) -> String {
        let text = files::read_text(self.editor_log()).unwrap_or_default();
        let skipped = text.chars().count().saturating_sub(200_000);
        text.chars().skip(skipped).collect()
    }

    fn editor_backups(&self) -> PathBuf {
        self.places.data.join("save-editor").join("backups")
    }

    fn back_up(&self, id: &str, target: &Path) -> Result<PathBuf> {
        let folder = self.editor_backups().join(id).join(files::iso_now().replace([':', '.'], "-"));
        files::make_folder(&folder)?;
        for file in files_of(target)? {
            std::fs::copy(&file, folder.join(files::name_of(&file)))?;
        }
        Ok(folder)
    }

    pub(crate) fn save_editors_command(&self, name: &str, options: &Value) -> Result {
        let (id, target) = (options.key("editor").text(), path_of(options.key("target")));
        match name {
            "list" => Ok(editors().clone()),
            "catalog" => catalog(id),
            "inspect" => {
                let result = inspect(id, &target);
                let name = files::name_of(&target);
                self.editor_note(&match &result {
                    Ok(found) => format!("[{id}] opened {name}: {} character(s)", list(&found["characters"]).len()),
                    Err(error) => format!("[{id}] could not open {name}: {error}"),
                });
                result
            }
            "apply" => {
                editor(id)?;
                let backup = files::text(self.back_up(id, &target)?);
                let words = |list: &Value, between: &str| crate::js::list(list).iter().map(Js::text).collect::<Vec<_>>().join(between);
                match apply(id, &target, options.key("changes")) {
                    Ok(result) => {
                        let changes = words(&result["changes"], "; ");
                        self.editor_note(&format!("[{id}] saved {} (backup in {backup}): {}", words(&result["written"], ", "), if changes.is_empty() { "no change" } else { &changes }));
                        Ok(merge(&result, json!({ "backup": backup })))
                    }
                    Err(error) => {
                        self.editor_note(&format!("[{id}] could not save: {error}"));
                        Err(error)
                    }
                }
            }
            "find" => Ok(find_save_folder(&path_of(options)).map_or(Value::Null, |folder| files::text(folder).into())),
            "log" => Ok(self.save_editors_log().into()),
            "note" => {
                self.editor_note(&cut(options.text(), 500));
                Ok(Value::Null)
            }
            "show-backups" => {
                files::make_folder(self.editor_backups())?;
                self.host.open_path(&self.editor_backups()).map(|()| Value::Null)
            }
            "choose" => Ok(self.choose_save(options).map_or(Value::Null, |path| files::text(path).into())),
            _ => unknown(&format!("save-editors:{name}")),
        }
    }

    fn choose_save(&self, options: &Value) -> Option<PathBuf> {
        let kind = options.key("kind").text();
        if !options.key("file").truthy() {
            return self.pick(Pick { title: crate::i18n::t("Choose the decrypted save folder"), folder: true, ..Default::default() }).into_iter().next();
        }
        // userdata files have no extension: every file is shown for them.
        let known = match kind { "memory.dat" => Some("dat"), "ue4savegame" => Some("sav"), _ => None };
        let mut filters: Vec<(String, Vec<&'static str>)> = known.map(|extension| (kind.into(), vec![extension])).into_iter().collect();
        filters.push((crate::i18n::t("All files"), Vec::new()));
        let title = crate::i18n::t("Choose the decrypted {0} file").replace("{0}", if kind.is_empty() { "save" } else { kind });
        self.pick(Pick { title, filters, ..Default::default() }).into_iter().next()
    }
}

/// Command line of the editors, to use them without the app:
///     gte-cli editors | inspect <editor> <save> | catalog <editor>
///     gte-cli apply <editor> <save>   (JSON changes on standard input)
pub fn command_line(arguments: &[String]) -> Result {
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments[..] {
        ["editors"] => Ok(editors().clone()),
        ["inspect", id, save] => inspect(id, Path::new(save)),
        ["catalog", id] => catalog(id),
        ["apply", id, save] => {
            let text = std::io::read_to_string(std::io::stdin())?;
            let changes = serde_json::from_str(if text.trim().is_empty() { "{}" } else { &text }).map_err(|error| Error::new(error.to_string()))?;
            apply(id, Path::new(save), &changes)
        }
        _ => bail!("gte-cli editors | inspect <editor> <save> | catalog <editor> | apply <editor> <save> (JSON changes on standard input)"),
    }
}
