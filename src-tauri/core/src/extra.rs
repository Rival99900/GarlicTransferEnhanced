//! The commands of the Help, Settings and Console pages: updates, network,
//! GarlicSaves status, history, bug report, migration of the library.
use crate::app::{path_of, unknown, App};
use crate::error::{Error, Result};
use crate::files;
use crate::i18n;
use crate::js::{list, merge, Js};
use crate::{bail, console, extras, garlic, migration, network, pairings, project, report, session_log, titles, updates};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

/// Links of the release notes: only these sites open.
fn note_link(address: &str) -> Result<String> {
    let known = ["github.com", "ko-fi.com", "garlicsaves.com", "www.garlicsaves.com"];
    url::Url::parse(address).ok().filter(|url| url.scheme() == "https" && known.contains(&url.host_str().unwrap_or("")))
        .map(String::from).ok_or_else(|| Error::new("Unknown link"))
}

/// The name in the installations of the GarlicSaves account: it tells this app
/// from the official one on the same PC, which has the same default name.
fn installation_name(shown: &str) -> String {
    match shown.trim() {
        "" | "GarlicTransfer" | project::PRODUCT | project::DISPLAY => project::PRODUCT.into(),
        shown => format!("{} ({shown})", project::PRODUCT),
    }
}

impl App {
    pub(crate) fn extra_command(self: &Arc<Self>, command: &str, args: &[Value]) -> Result {
        let arg = |index: usize| args.get(index).unwrap_or(&Value::Null);
        let first = arg(0);
        match command {
            "device:authorize" => self.authorize(first),
            "updates:check" => {
                let kind = updates::install_kind(self.places.packaged);
                let found = updates::check(&self.places.version, self.load().key("proxyUrl").text(), kind)?;
                *self.last_update.lock().unwrap() = found.clone();
                Ok(merge(&found, json!({ "installKind": kind, "autoInstall": updates::can_install(&found, kind) })))
            }
            "updates:install" => self.install_update(),
            "updates:open" => {
                if !updates::is_update_url(first.text()) {
                    bail!("Invalid update download URL");
                }
                self.host.open_link(first.text()).map(|()| Value::Null)
            }
            "windows:firewall-helper" => network::allow_firewall().map(|()| Value::Null),
            "windows:network-status" => network::status(first),
            "windows:adapter-properties" | "windows:set-network-profile" => {
                self.stable_network()?;
                if self.transferring() || self.editor.running() {
                    bail!("Finish the active transfer or save operation before changing network settings.");
                }
                let _changing = self.begin("network", "Wait for the network settings change to finish.")?;
                if command == "windows:adapter-properties" { network::open_adapters(first, arg(1)) } else { network::set_profile(first, arg(1), arg(2)) }
            }
            "enhanced:about" => Ok(project::about(&self.places.version)),
            "enhanced:platform-info" => Ok(json!({ "platform": updates::System::current().id(), "arch": updates::arch(), "chromeos": console::chromeos() })),
            "enhanced:whats-new" => {
                let file = self.places.resources.join("release-notes").join(format!("v{}.md", self.places.version));
                Ok(json!({ "version": self.places.version, "notes": files::read_text(file).unwrap_or_default() }))
            }
            "enhanced:support-links" => Ok(project::support_links()),
            "enhanced:open-support" => {
                let link = project::support_link(first.text()).ok_or_else(|| Error::new("Unknown support link"))?;
                self.host.open_link(link).map(|()| Value::Null)
            }
            "enhanced:open-link" => self.host.open_link(&note_link(first.text())?).map(|()| Value::Null),
            "enhanced:zoom" => Ok(self.host.zoom(first.as_f64()).into()),
            "enhanced:reload-window" => self.reload_window(),
            // ---- Network ----
            "enhanced:network-check" => self.network_check(first),
            "enhanced:network-repair" => {
                network::repair(&self.load())?;
                self.say("[network] Network repaired: Private network, firewall rule for the PS5, old or blocking rules removed.");
                Ok(true.into())
            }
            "enhanced:open-network-settings" => match network::settings_page(first.text()) {
                Some(page) => self.host.open_link(page).map(|()| true.into()),
                None => Ok(false.into()),
            },
            "enhanced:local-oracle-test" => {
                self.idle()?;
                let result = self.helper.check_oracle(first.text())?;
                let steps: Vec<String> = list(&result["steps"]).iter().map(|step| format!("{} {}", step["id"].text(), step["state"].text())).collect();
                self.say(&format!("[local] Jailbroken PS5 test: {}", steps.join(", ")));
                Ok(result)
            }
            // ---- GarlicSaves ----
            "garlic:cloud-list" => {
                let mut answer = crate::cloud::state(&self.load());
                let state = answer.key("state").text().to_string();
                if !["ok", "signedOut"].contains(&state.as_str()) {
                    self.say(&format!("[cloud] GarlicSaves cloud: {state} {}", answer.key("error").text()));
                }
                let names: serde_json::Map<String, Value> = list(answer.key("backups")).iter()
                    .map(|item| item.key("title_id").text().to_uppercase()).filter(|title| !title.is_empty())
                    .map(|title| (title.clone(), titles::title_name(&title))).filter(|(_, name)| name != "Unknown title")
                    .map(|(title, name)| (title, name.into())).collect();
                answer["names"] = names.into();
                // No space: a member without the cloud reads something else than someone who is not one.
                if state == "ok" && answer.key("write") != &Value::Bool(true) {
                    let account = garlic::read_account(&self.load());
                    answer["membership"] = account.key("membership").clone();
                }
                Ok(answer)
            }
            "garlic:cloud-delete" => crate::cloud::Client::new(&self.load())
                .ok_or_else(|| Error::new("Sign in to GarlicSaves first."))?.delete(first.text()),
            "enhanced:garlic-status" => Ok(self.garlic_status(first.key("force") == &Value::Bool(true))),
            "enhanced:garlic-status-watch" => Ok(self.watch_garlic(*first.key("on") == Value::Bool(true)).into()),
            "enhanced:priority-status" => {
                let settings = self.load();
                Ok(garlic::with_cloud(garlic::read_account(&settings), || crate::cloud::Client::new(&settings).map(|client| client.list())))
            }
            "enhanced:priority-open" => {
                let settings = self.load();
                let server = settings.key("serverUrl").text();
                self.host.priority_window(&garlic::priority_page(first.text(), server)?, server, settings.key("proxyUrl").text())?;
                Ok(json!({ "closed": true }))
            }
            // ---- Library ----
            "enhanced:saves-folder-check" => {
                let mut places = vec![self.places.documents.join("GarlicTransferEnhanced"), self.places.documents.join("GarlicTransfer")];
                if cfg!(windows) {
                    places.extend(('C'..='Z').flat_map(|drive| [project::PRODUCT, "GarlicTransfer"].map(|name| PathBuf::from(format!(r"{drive}:\{name}")))));
                }
                Ok(extras::check_saves_folder(first.key("root").text(), first.key("hostId"), &places))
            }
            "enhanced:auto-backup-snapshot" => extras::auto_backup(first),
            "enhanced:import-android-backup" => {
                let root = first.key("root").text();
                if root.is_empty() {
                    bail!("Choose the saves folder first.");
                }
                let Some(file) = self.pick_file("ZIP", vec!["zip"]) else { return Ok(Value::Null) };
                let result = self.python.json("dt_android_import", &[&files::text(file), root], "the import stopped")?;
                if result.key("error").truthy() { Err(Error::new(result["error"].string())) } else { Ok(result) }
            }
            "enhanced:library-migration" => Ok(migration::status(self.places.legacy_library.as_deref(), &path_of(self.load().key("output")), &self.places.data)),
            "enhanced:library-migration-copy" => {
                self.idle()?;
                let _copying = self.begin("copy", "Finish the current transfer or save operation first.")?;
                migration::copy_library(self.places.legacy_library.as_deref(), &path_of(self.load().key("output")), &self.places.data,
                    |copied| self.say(&format!("[library] Copied {copied} files from GarlicTransfer…")))
            }
            "enhanced:library-migration-use-legacy" => {
                self.idle()?;
                let Some(legacy) = &self.places.legacy_library else { bail!("No GarlicTransfer library to use.") };
                self.settings.change(json!({ "output": legacy, "assets": legacy }))?;
                migration::remember(&self.places.data, json!({ "decision": "use-legacy" }))?;
                Ok(json!({ "output": legacy }))
            }
            "enhanced:library-migration-dismiss" => migration::remember(&self.places.data, json!({ "decision": "dismissed" })).map(|()| true.into()),
            "enhanced:forget-pairings" => {
                if self.transferring() {
                    bail!("Finish the current transfer first.");
                }
                let forgotten = pairings::forget_all(&self.places.data)?;
                if !self.remembers_pairings() {
                    pairings::forget_all(&self.pairing_root()?)?;
                }
                Ok(json!({ "forgotten": forgotten }))
            }
            // ---- History, logs, reports, settings file ----
            "enhanced:history" => Ok(self.watch.history.list().into()),
            "enhanced:history-clear" => self.watch.history.clear().map(|()| json!([])),
            "enhanced:logs-folder" => match &self.log {
                Some(log) => Ok(self.host.open_path(&log.folder).is_ok().into()),
                None => Ok(false.into()),
            },
            "enhanced:previous-session" => Ok(self.log.as_ref().map_or(Value::Null, session_log::SessionLog::previous_session)),
            "enhanced:bug-summary" => Ok(report::summary(&self.about_app(), first).into()),
            "enhanced:bug-report" => self.bug_report(first.text(), arg(1)),
            "enhanced:settings-export" => self.export_settings(first.key("preferences")),
            "enhanced:settings-import" => self.import_settings(),
            _ => unknown(command),
        }
    }

    fn authorize(&self, options: &Value) -> Result {
        let _authorizing = self.begin("authorize", "Installation authorization is already in progress")?;
        let settings = self.settings.load()?;
        let given = |name: &str| if options.key(name).is_null() { settings[name].string() } else { options[name].string() };
        let (server, proxy) = (given("serverUrl"), crate::http::proxy_address(&given("proxyUrl"))?);
        let name = installation_name(settings["uploadDisplayName"].text());
        let result = garlic::authorize(&server, &proxy, &name, |pending| {
            let event = |kind: &str| self.host.emit("device:event", merge(&json!({ "type": kind }), pending.clone()));
            event("pending");
            if self.host.open_link(pending["verificationUri"].text()).is_err() {
                event("browser-open-failed");
                self.say("[authorization] Could not open the default browser. Copy the authorization link into a browser to continue.");
            }
        })?;
        self.settings.change(merge(&result, json!({ "serverUrl": server, "proxyUrl": proxy })))?;
        Ok(json!({ "installationId": result["installationId"], "authorizedUser": result["authorizedUser"] }))
    }

    fn install_update(&self) -> Result {
        let (update, kind) = (self.last_update.lock().unwrap().clone(), updates::install_kind(self.places.packaged));
        if !updates::can_install(&update, kind) {
            bail!("This copy cannot install updates by itself. Download the update from the release page.");
        }
        self.idle()?;
        let _installing = self.begin("update", "The update is already being installed.")?;
        let progress = |detail: Value| self.host.emit("updates:progress", detail);
        let file = updates::download(&update, self.load().key("proxyUrl").text(), &self.temp.update_folder(),
            |received, total| progress(json!({ "phase": "download", "received": received, "total": total })))?;
        self.idle()?;
        progress(json!({ "phase": "install" }));
        updates::install(&file, kind)?;
        let host = self.host.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(800));
            host.quit();
        });
        Ok(json!({ "installing": true }))
    }

    fn network_check(&self, ps5: &Value) -> Result {
        let settings = self.load();
        let ps5 = console::ipv4(ps5.text().trim());
        let mut results = network::card_checks(&network::cards(), ps5);
        if let Some(host) = ps5 {
            let port = settings["discoveryPort"].string();
            let route = json!([{ "bind": "", "target": host.to_string() }]).to_string();
            let answered = self.discover(&["dt_discovery", "--routes", &route, "--port", &port]).is_ok_and(|found| !found.is_empty());
            results.push(network::reach_check(answered || network::ping(host), answered));
        }
        results.extend(network::system_checks());
        results.push(network::port_check(&settings, self.transferring()));
        results.push(network::ipv6_check());
        let short: Vec<String> = results.iter().map(|item| format!("{}:{}", item["state"].text(), item["id"].text())).collect();
        if let Some(log) = &self.log {
            log.write("log", &json!({ "message": format!("[network-check] {}", short.join(" ")) }));
        }
        // Titles only in a bug report, no address.
        *self.last_network_check.lock().unwrap() = results.iter().map(|item| json!({ "state": item["state"], "title": item["title"] })).collect();
        Ok(json!({ "platform": updates::System::current().id(), "steps": network::steps(&results), "results": results }))
    }

    // ---- GarlicSaves ----

    fn garlic_status(&self, force: bool) -> Value {
        let settings = self.load();
        let status = self.garlic.read(settings.key("serverUrl").text(), settings.key("proxyUrl").text(), force).unwrap_or_else(|error| json!({ "error": error.message }));
        if force {
            self.host.emit("enhanced:garlic-status-update", json!({ "status": status, "checkedAt": files::iso_now() }));
        }
        status
    }

    /// Every five seconds while the interface shows the statistics.
    fn watch_garlic(&self, on: bool) -> bool {
        if self.watching_garlic.swap(on, Ordering::SeqCst) || !on {
            return on;
        }
        let app = self.arc();
        std::thread::spawn(move || {
            let Ok(_watching) = app.begin("garlic-watch", "") else { return };
            while app.watching_garlic.load(Ordering::SeqCst) {
                let failed = app.garlic_status(true).key("error").truthy();
                let pause = if failed { 15 } else if app.host.hidden() { 10 } else { 5 };
                for _ in 0..pause * 5 {
                    if app.watching_garlic.load(Ordering::SeqCst) {
                        std::thread::sleep(Duration::from_millis(200));
                    }
                }
            }
        });
        true
    }

    // ---- Bug report ----

    fn about_app(&self) -> Value {
        json!({ "version": self.places.version, "packaged": self.places.packaged, "portable": updates::portable_file().is_some(), "engine": self.places.engine,
            "language": i18n::language(), "systemLanguages": self.places.languages, "installKind": updates::install_kind(self.places.packaged), "chromeos": console::chromeos() })
    }

    fn bug_report(&self, log: &str, problem: &Value) -> Result {
        let name = format!("GarlicTransferEnhanced-bug-report-{}.zip", files::iso_now()[..16].replace([':', 'T'], "-"));
        let Some(target) = self.pick_save(&files::text(self.places.downloads.join(name)), Some(("ZIP archive", "zip"))) else { return Ok(Value::Null) };
        let settings = self.load();
        let python = crate::process::run(crate::process::command(self.python.program()).arg("--version"), Duration::from_secs(5));
        let garlic = if settings.key("useRemoteOracle").truthy() { self.garlic_status(false) } else { Value::Null };
        let start = log.len().saturating_sub(2_000_000);
        let start = (start..=log.len()).find(|at| log.is_char_boundary(*at)).unwrap_or(0);
        let data = report::Report {
            app: self.about_app(), settings: &settings, history: self.watch.history.list(), log: &log[start..],
            previous_log: self.log.as_ref().and_then(|log| log.previous.as_ref()).map(|(file, _)| session_log::tail(file)).unwrap_or_default(),
            editor_log: self.save_editors_log(), problem, garlic, network: self.last_network_check.lock().unwrap().clone(),
            python: python.map(|output| String::from_utf8_lossy(&[output.stdout, output.stderr].concat()).trim().to_string()).unwrap_or_else(|error| format!("not found ({error})")),
        }.zip()?;
        std::fs::write(&target, &data)?;
        self.host.show_in_folder(&target);
        Ok(json!({ "name": files::name_of(&target), "bytes": data.len() }))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_the_installation_after_this_app() {
        for shown in ["", "GarlicTransfer", "GarlicTransfer Enhanced"] {
            assert_eq!(super::installation_name(shown), "GarlicTransferEnhanced");
        }
        assert_eq!(super::installation_name(" PC salon "), "GarlicTransferEnhanced (PC salon)");
    }
}
