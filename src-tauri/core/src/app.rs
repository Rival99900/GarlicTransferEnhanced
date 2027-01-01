//! The app behind the window: its state, its guards, and `call`, which
//! answers every command of the interface (src/bridge.ts).
use crate::accounts::Accounts;
use crate::error::{Error, Result};
use crate::files;
use crate::host::{Host, Question};
use crate::i18n::{self, t};
use crate::js::{list, merge, Js};
use crate::python::Python;
use crate::session_log::SessionLog;
use crate::settings::Settings;
use crate::temp::Temp;
use crate::transfer::Session;
use crate::watch::{History, Watch};
use crate::worker::Helper;
use crate::{bail, garlic, project};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};

/// Where things are on this PC, found by src-tauri when it starts.
#[derive(Clone, Debug, Default)]
pub struct Places {
    /// Settings, accounts, pairings, logs.
    pub data: PathBuf,
    pub documents: PathBuf,
    pub downloads: PathBuf,
    pub temp: PathBuf,
    /// poc/, python/, release-notes/, data/skins/ (not "skins/": on Windows that
    /// is the same folder as "Skins", the one of the person)
    pub resources: PathBuf,
    /// "Skins", next to the app
    pub skins: PathBuf,
    /// The library of the official GarlicTransfer
    pub legacy_library: Option<PathBuf>,
    pub library: PathBuf,
    pub config: PathBuf,
    pub packaged: bool,
    pub version: String,
    /// "WebView2 131.0", for the bug report
    pub engine: String,
    pub languages: Vec<String>,
}

pub struct App {
    pub places: Places,
    pub host: Arc<dyn Host>,
    pub settings: Settings,
    pub accounts: Accounts,
    pub python: Arc<Python>,
    pub temp: Arc<Temp>,
    pub helper: Helper,
    pub watch: Watch,
    pub log: Option<SessionLog>,
    pub garlic: garlic::Status,
    pub(crate) active: Mutex<Option<Arc<Session>>>,
    pub(crate) pairing: Mutex<Pairing>,
    pub(crate) storage: Mutex<()>,
    pub(crate) storage_count: AtomicUsize,
    pub(crate) editor: crate::editor::State,
    pub(crate) guided: crate::guided::Sessions,
    pub(crate) last_update: Mutex<Value>,
    pub(crate) last_network_check: Mutex<Value>,
    pub(crate) names_error: Mutex<String>,
    pub(crate) watching_garlic: AtomicBool,
    busy: Mutex<Vec<&'static str>>,
    me: Weak<App>,
}

/// Where new pairings go: kept, or forgotten when the app closes.
pub(crate) struct Pairing {
    remember: bool,
    /// Asked during a transfer, applied when it ends.
    pending: Option<bool>,
    session: Option<PathBuf>,
}

/// One thing at a time: released when it goes out of scope.
pub struct Busy<'a>(&'a App, &'static str);

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.busy.lock().unwrap().retain(|name| *name != self.1);
    }
}

struct Counted<'a>(&'a AtomicUsize);

impl Drop for Counted<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

pub struct Library { pub root: PathBuf, pub saves: PathBuf }

/// Old names of the storage inside messages.
fn storage_text(text: &str) -> String {
    text.replace("Local PC saves folder", "Save storage").replace("Local PC folder", "Save storage").replace("Local PC save", "stored save")
        .replace("Choose it again.", "Choose Save storage again.").replace("Choose the destination again.", "Refresh the library.")
}

impl App {
    pub fn new(places: Places, host: Arc<dyn Host>) -> Arc<Self> {
        let official: Vec<PathBuf> = project::UPSTREAM_DATA.iter().filter_map(|name| places.data.parent().map(|folder| folder.join(name))).collect();
        let moved = places.legacy_library.as_deref().map(|legacy| (legacy, places.library.as_path()));
        let imported = if places.packaged { crate::migration::import_upstream(&places.data, &official, moved) } else { Ok(None) };
        let temp = Arc::new(Temp::new(places.temp.clone()));
        let settings = Settings::new(places.config.clone(), places.library.clone());
        let loaded = settings.load().unwrap_or_default();
        i18n::set_language(&i18n::resolve(loaded.key("uiLanguage").text(), &places.languages));
        let log = SessionLog::open(places.data.join("logs"), &places.version).ok();
        let work = if places.packaged { places.data.clone() } else { places.resources.clone() };
        let _ = files::make_folder(&work);
        let app = Arc::new_cyclic(|me: &Weak<App>| {
            let weak = me.clone();
            let helper_log = Arc::new(move |message: &str| if let Some(app) = weak.upgrade() { app.say(message) });
            App {
                accounts: Accounts::new(places.data.join("account-list.json")),
                python: Arc::new(Python::new(places.resources.clone(), work, temp.clone())),
                helper: Helper::new(helper_log),
                watch: Watch::new(host.clone(), History::new(places.data.join("transfer-history.json"))),
                pairing: Mutex::new(Pairing { remember: *loaded.key("rememberPairing") != Value::Bool(false), pending: None, session: None }),
                editor: crate::editor::State::new(temp.root.join("save-editor")),
                guided: Mutex::default(), garlic: garlic::Status::default(), active: Mutex::default(), storage: Mutex::default(), storage_count: AtomicUsize::new(0),
                last_update: Mutex::default(), last_network_check: Mutex::default(),
            names_error: Mutex::default(), watching_garlic: AtomicBool::new(false),
                busy: Mutex::default(), me: me.clone(), places, host, settings, temp, log,
            }
        });
        app.started(imported);
        app
    }

    pub(crate) fn arc(&self) -> Arc<App> {
        self.me.upgrade().expect("the app is running")
    }

    /// What to say once the interface is there; see `ready`.
    fn started(&self, imported: Result<Option<Value>>) {
        let message = match imported {
            Ok(None) => return,
            Err(error) => format!("[enhanced] Could not import GarlicTransfer settings: {error}"),
            Ok(Some(result)) => {
                let mut parts = vec!["settings".to_string()];
                if result["accounts"] == true {
                    parts.push("saved account names".into());
                }
                if result["pairings"] != 0 {
                    parts.push(format!("{} PS5 pairing(s)", result["pairings"]));
                }
                format!("[enhanced] Imported {} from GarlicTransfer. Authorize this installation in Settings to use GarlicSaves workers.", parts.join(", "))
            }
        };
        *self.last_update.lock().unwrap() = json!({ "welcome": message });
    }

    /// The interface is loaded for the first time: checks that may wait.
    pub fn ready(self: &Arc<Self>) {
        let app = self.clone();
        std::thread::spawn(move || {
            let welcome = std::mem::take(&mut *app.last_update.lock().unwrap());
            if welcome.key("welcome").is_string() {
                app.say(welcome["welcome"].text());
            }
            if cfg!(target_os = "linux") {
                app.check_python();
            } else if !crate::process::ready(app.python.program()) {
                app.say(&format!("[python] The Python of the app does not start: {}", app.python.program().display()));
                app.host.ask(Question { kind: "warning", title: project::DISPLAY.into(), message: t("Python is not ready for transfers"),
                    detail: t("The Python that comes with the app is missing or blocked. An antivirus may have removed it: allow the app there, then install it again."),
                    cancel: String::new(), accept: "OK".into() });
            }
            std::thread::sleep(std::time::Duration::from_secs(3));
            let swept = app.temp.sweep();
            // Less than 0.1 MB is not worth a line of the log.
            if swept["bytes"].number() >= 104_858.0 {
                app.say(&format!("[storage] Removed {:.1} MB of temporary files left by an earlier session.", swept["bytes"].number() / 1048576.0));
            }
        });
    }

    fn check_python(&self) {
        let Some((missing, command)) = crate::process::missing_python(self.python.program()) else { return };
        let what = missing.join(", ").replace("python", "python3");
        self.say(&format!("[python] Missing on this PC: {what}. Install with: {command}"));
        self.host.ask(Question { kind: "warning", title: project::DISPLAY.into(), message: t("Python is not ready for transfers"),
            detail: format!("{} {what}\n\n{}\n{command}", t("Missing on this PC:"), t("Install it with this command in a terminal, then restart the app:")),
            cancel: String::new(), accept: "OK".into() });
    }

    // ---- Events ----

    /// An event of the transfer pages, also kept in the log and the history.
    pub fn send(&self, kind: &str, mut detail: Value) {
        if kind == "entries" {
            name_titles(&mut detail);
        }
        let closing = self.watch.event(kind, &detail);
        if let Some(log) = &self.log {
            log.write(kind, &detail);
        }
        self.host.emit("transfer:event", merge(&json!({ "type": kind }), detail));
        if let Some(line) = closing {
            self.say(&line);
        }
    }

    pub fn say(&self, message: &str) {
        self.send("log", json!({ "message": message }));
    }

    pub(crate) fn status(&self, message: &str) {
        self.send("status", json!({ "step": 3, "message": message }));
    }

    // ---- Guards ----

    pub fn begin(&self, name: &'static str, message: &str) -> Result<Busy<'_>> {
        let mut busy = self.busy.lock().unwrap();
        if busy.contains(&name) {
            bail!("{message}");
        }
        busy.push(name);
        Ok(Busy(self, name))
    }

    pub(crate) fn stable_network(&self) -> Result<()> {
        if self.busy.lock().unwrap().contains(&"network") {
            bail!("Wait for the network settings change to finish.");
        }
        Ok(())
    }

    pub(crate) fn transferring(&self) -> bool {
        self.active.lock().unwrap().is_some()
    }

    pub fn idle(&self) -> Result<()> {
        if self.transferring() || self.editor.running() || self.storage_count.load(Ordering::SeqCst) > 0 {
            bail!("Finish the current transfer or save operation first.");
        }
        Ok(())
    }

    // ---- Settings ----

    pub fn load(&self) -> Value {
        self.settings.load().unwrap_or_default()
    }

    fn save_settings(&self, new: &Value) -> Result {
        let previous = self.settings.load()?;
        let output = new.key("output").text();
        if !output.is_empty() && files::resolve(output) != files::resolve(previous["output"].text()) && self.idle().is_err() {
            bail!("Finish the current transfer or save operation before changing Save storage.");
        }
        // These two have their own switch in the interface.
        let kept = json!({ "useRemoteOracle": previous["useRemoteOracle"], "youtubeMode": previous["youtubeMode"] });
        self.settings.save(&merge(new, kept))?;
        if let Some(remember) = new.key("rememberPairing").as_bool() {
            self.remember_pairings(remember);
        }
        Ok((self.wanted_language() != i18n::language()).into())
    }

    fn wanted_language(&self) -> String {
        i18n::resolve(self.load().key("uiLanguage").text(), &self.places.languages)
    }

    fn reload(&self) -> Result {
        if self.transferring() {
            return Ok(false.into());
        }
        let language = self.wanted_language();
        i18n::set_language(&language);
        self.host.reload(&language, "settings")?;
        Ok(true.into())
    }

    // ---- Pairings ----

    pub(crate) fn pairing_root(&self) -> Result<PathBuf> {
        let mut pairing = self.pairing.lock().unwrap();
        if pairing.remember {
            return Ok(self.places.data.clone());
        }
        if pairing.session.is_none() {
            pairing.session = Some(files::temporary_folder(&self.temp.folder("pairing")?, "pairing-")?);
        }
        Ok(pairing.session.clone().unwrap())
    }

    pub(crate) fn remembers_pairings(&self) -> bool {
        self.pairing.lock().unwrap().remember
    }

    /// Kept for the end of the transfer when one is running.
    fn remember_pairings(&self, remember: bool) {
        let running = self.transferring();
        let mut pairing = self.pairing.lock().unwrap();
        if running {
            pairing.pending = Some(remember);
            return;
        }
        pairing.pending = None;
        let kept = match (&pairing.session, remember && !pairing.remember) {
            (Some(session), true) => crate::pairings::copy_missing(&session.join("pairings"), &self.places.data.join("pairings")).err(),
            _ => None,
        };
        pairing.remember = remember;
        drop(pairing);
        if let Some(error) = kept {
            self.say(&format!("[pairing] Could not keep this session's pairing: {error}"));
        }
    }

    pub(crate) fn apply_pending_pairing(&self) {
        let pending = self.pairing.lock().unwrap().pending;
        if let Some(remember) = pending {
            self.remember_pairings(remember);
        }
    }

    // ---- Save storage ----

    pub fn library(&self) -> Result<Library> {
        let output = self.settings.load()?;
        let output = output["output"].text().trim();
        if output.is_empty() {
            bail!("Choose Save storage first.");
        }
        let library = files::resolve(output);
        files::make_folder(&library)?;
        let saves = files::real_path(&library)?.join(crate::layout::SAVES);
        files::make_folder(&saves)?;
        if !files::is_folder(&library) || !files::is_folder(&saves) {
            bail!("Linked save storage is not supported.");
        }
        Ok(Library { root: saves.parent().unwrap().to_path_buf(), saves })
    }

    /// Runs one storage operation at a time. `entry` is checked first;
    /// `expected` is the storage the interface was showing.
    pub fn with_storage<T>(&self, entry: &Value, expected: &Value, action: impl FnOnce(&Library) -> Result<T>) -> Result<T> {
        self.storage_count.fetch_add(1, Ordering::SeqCst);
        let _counted = Counted(&self.storage_count);
        let _one_at_a_time = self.storage.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let run = || {
            let library = self.library()?;
            if expected.truthy() && files::resolve(expected.text()) != library.saves {
                bail!("Save storage changed. Refresh the library.");
            }
            let id = entry.string();
            if id.starts_with("LocalFolder/") {
                let folder = crate::storage::local_folder(&library.root)?;
                crate::storage::local_selection(&folder, &id, id.rsplit('/').next().unwrap_or(""))?;
            } else if !entry.is_null() {
                self.python.json("dt_storage", &["validate", &files::text(&library.root), &id], "Could not validate Save storage.")?;
            }
            action(&library)
        };
        run().map_err(|error| Error { message: storage_text(&error.message), ..error })
    }

    pub fn storage_inventory(&self) -> Result {
        self.with_storage(&Value::Null, &Value::Null, |library| {
            let root = files::text(&library.root);
            let (inventory, validated, local) = std::thread::scope(|scope| {
                let stored = scope.spawn(|| crate::storage::inventory(&library.saves));
                let validated = scope.spawn(|| self.python.json("dt_storage", &["inventory", &root], "Could not validate Save storage."));
                let local = crate::storage::local_folder(&library.root)
                    .and_then(|folder| crate::storage::local_inventory(&folder, &self.python, &Default::default()));
                (stored.join().unwrap(), validated.join().unwrap(), local)
            });
            let validated = validated?;
            let local = local.unwrap_or_else(|error| json!({ "entries": [], "warnings": [format!("Could not read LocalFolder: {error}")] }));
            let places = json!({ "storageRoot": files::text(&library.saves), "libraryRoot": root });
            let allowed = list(validated.key("entryIds"));
            let mut entries: Vec<Value> = list(&inventory["entries"]).iter().filter(|entry| allowed.contains(&entry["id"])).map(|entry| {
                merge(&merge(entry, places.clone()), json!({ "name": crate::titles::title_name(entry["title"].text()), "accountId": entry["owner"],
                    "storage": true, "kind": "save", "downloaded": true }))
            }).collect();
            // The name the player gave, else the one of the PS5.
            let accounts = self.accounts.state();
            let consoles = crate::layout::account_names(&library.root);
            let name = |id: &Value| list(&accounts["accounts"]).iter().find(|account| account["id"] == *id).map(|account| account["name"].clone())
                .filter(Js::truthy).or_else(|| consoles.get(id.text()).map(|name| json!(name))).unwrap_or(id.clone());
            let mut users: Vec<Value> = list(&inventory["users"]).iter().filter(|user| entries.iter().any(|entry| entry["owner"] == user["id"]))
                .map(|user| json!({ "id": user["id"], "name": name(&user["id"]) })).collect();
            users.push(json!({ "id": "localfolder", "name": "LocalFolder" }));
            entries.extend(list(&local["entries"]).iter().map(|entry| {
                let named = if entry["titleId"].truthy() { json!({ "name": crate::titles::title_name(entry["titleId"].text()) }) } else { json!({}) };
                merge(&merge(entry, places.clone()), named)
            }));
            let warnings: Vec<String> = [&inventory, &validated, &local].iter().flat_map(|part| list(part.key("warnings"))).map(|text| storage_text(text.text())).collect();
            Ok(json!({ "root": files::text(&library.saves), "libraryRoot": root, "active": true, "entries": entries, "users": users, "warnings": warnings }))
        })
    }

    // ---- The end ----

    /// Stops everything; the window waits for it before closing.
    pub fn close(&self) {
        self.watching_garlic.store(false, Ordering::SeqCst);
        self.stop_transfer();
        self.editor.close();
        drop(self.storage.lock());
        self.helper.close();
        if let Some(log) = &self.log {
            log.close();
        }
        self.temp.close();
    }

    // ---- Commands ----

    pub fn call(self: &Arc<Self>, command: &str, args: &[Value]) -> Result {
        let arg = |index: usize| args.get(index).unwrap_or(&Value::Null);
        let (first, second) = (arg(0), arg(1));
        let (group, name) = command.split_once(':').unwrap_or((command, ""));
        match group {
            "transfer" | "upload" | "local" | "storage" | "dialog" => self.transfer_command(command, first, second),
            "save-editor" => self.editor_command(name, first),
            "guided" => self.guided_command(name, first),
            "save-editors" => self.save_editors_command(name, first),
            "enhanced" | "garlic" | "updates" | "windows" | "device" => self.extra_command(command, args),
            "skins" => {
                let bundled = self.places.resources.join("data/skins");
                Ok(match name {
                    "list" => crate::skins::list(&bundled, &self.places.skins),
                    "mascot" => crate::skins::mascot(&bundled, &self.places.skins, first.text()),
                    "theme" => crate::skins::theme(&bundled, &self.places.skins, first.text()),
                    "open" => {
                        files::make_folder(&self.places.skins)?;
                        self.host.open_path(&self.places.skins)?;
                        files::text(&self.places.skins).into()
                    }
                    _ => return unknown(command),
                })
            }
            "accounts" => match name {
                "get" => Ok(self.accounts.state()),
                "add" => self.accounts.add(first, second),
                "rename" => self.accounts.rename(first, second),
                "remove" => self.accounts.remove(first),
                "select" => self.accounts.select(first),
                "display-mode" => self.accounts.display_mode(first),
                "use-current" => self.accounts.use_current(first),
                _ => unknown(command),
            },
            "settings" => match name {
                "get" => self.settings.load(),
                "set" => self.save_settings(first),
                "youtube-mode" | "worker-mode" => {
                    if !first.is_boolean() {
                        bail!("{}", if name == "worker-mode" { "Choose local or GarlicWorker mode." } else { "Choose whether Privacy mode is enabled." });
                    }
                    let setting = if name == "worker-mode" { "useRemoteOracle" } else { "youtubeMode" };
                    self.settings.change(json!({ setting: first }))?;
                    Ok(first.clone())
                }
                "test-proxy" => Ok(crate::http::test_proxy(first).unwrap_or_else(|error| json!({ "error": error.message }))),
                "reload-language" => if self.wanted_language() == i18n::language() { Ok((!self.transferring()).into()) } else { self.reload() },
                _ => unknown(command),
            },
            "app" => match name {
                "version" => Ok(self.places.version.clone().into()),
                "confirm" => {
                    let message = first.text().trim();
                    if message.is_empty() || message.chars().count() > 4096 {
                        bail!("Enter a confirmation message up to 4096 characters.");
                    }
                    let Ok(_asking) = self.begin("confirm", "") else { return Ok(false.into()) };
                    Ok(self.host.ask(Question { kind: "question", title: project::DISPLAY.into(), message: message.into(), detail: String::new(),
                        cancel: t("Cancel"), accept: t("Continue") }).into())
                }
                _ => unknown(command),
            },
            _ => unknown(command),
        }
    }

    /// Settings exported to a file, and read back on another PC.
    pub(crate) fn export_settings(&self, preferences: &Value) -> Result {
        let name = format!("GarlicTransferEnhanced-settings-{}.json", &files::iso_now()[..10]);
        let Some(file) = self.host.save_file(&self.places.documents.join(name), (t("Settings file"), vec!["json"])) else { return Ok(Value::Null) };
        let backup = crate::extras::build_settings_file(&self.settings.load()?, &self.accounts.state()["accounts"], preferences, &self.places.version);
        files::write_private(&file, format!("{}\n", serde_json::to_string_pretty(&backup)?).as_bytes())?;
        Ok(json!({ "file": files::text(&file), "accounts": list(&backup["accounts"]).len() }))
    }

    pub(crate) fn import_settings(&self) -> Result {
        self.idle()?;
        let Some(file) = self.pick_file(&t("Settings file"), vec!["json"]) else { return Ok(Value::Null) };
        let backup = crate::extras::read_settings_file(&files::read_text(file)?)?;
        self.settings.change(backup["settings"].clone())?;
        if let Some(remember) = backup["settings"].key("rememberPairing").as_bool() {
            self.remember_pairings(remember);
        }
        let added = list(&backup["accounts"]).iter().filter(|account| {
            self.accounts.add(&account["id"], &account["name"]).or_else(|_| self.accounts.add(&account["id"], &json!(""))).is_ok()
        }).count();
        Ok(json!({ "preferences": backup["preferences"], "accounts": added, "skippedPaths": backup["skippedPaths"],
            "language": self.wanted_language() != i18n::language() }))
    }

    pub(crate) fn reload_window(&self) -> Result {
        self.reload()
    }

    /// Privacy mode: the file windows open in the saves folder, not in the
    /// last one used.
    pub(crate) fn private_start(&self) -> Option<PathBuf> {
        (self.load().key("youtubeMode") == true && self.places.library.is_dir()).then(|| self.places.library.clone())
    }

    pub(crate) fn pick(&self, mut pick: crate::host::Pick) -> Vec<PathBuf> {
        pick.start = self.private_start().or(pick.start);
        self.host.open_files(pick)
    }

    pub(crate) fn pick_file(&self, kind: &str, extensions: Vec<&'static str>) -> Option<PathBuf> {
        self.pick(crate::host::Pick { filters: vec![(kind.into(), extensions)], ..Default::default() }).into_iter().next()
    }

    pub(crate) fn pick_folder(&self) -> Option<PathBuf> {
        self.pick(crate::host::Pick { folder: true, ..Default::default() }).into_iter().next()
    }

    pub(crate) fn pick_save(&self, start: &str, filter: Option<(&str, &'static str)>) -> Option<PathBuf> {
        let start = match self.private_start() {
            Some(folder) => folder.join(files::name_of(Path::new(start))),
            None => PathBuf::from(start),
        };
        self.host.save_file(&start, filter.map_or((t("All files"), Vec::new()), |(name, extension)| (t(name), vec![extension])))
    }
}

pub(crate) fn unknown(command: &str) -> Result {
    bail!("Unknown command: {command}")
}

/// Adds the game name to entries that only have a title ID.
pub(crate) fn name_titles(data: &mut Value) {
    for entry in data.get_mut("entries").and_then(Value::as_array_mut).into_iter().flatten() {
        let name = crate::titles::title_name(entry.key("title").text());
        entry["name"] = name.into();
    }
}

/// A line of text shown for a path the interface gives.
pub(crate) fn path_of(value: &Value) -> PathBuf {
    PathBuf::from(value.text())
}
