//! Help → Report a problem: a ZIP with the logs and the state of the app,
//! without personal details.
use crate::console;
use crate::error::Result;
use crate::js::{cut, list, Js};
use crate::process::{command, run};
use serde_json::{json, Value};
use std::io::Write;
use std::net::IpAddr;
use std::sync::OnceLock;
use std::time::Duration;

/// The same patterns as the Privacy mode of the interface (private_text.ts).
pub fn redact(text: &str) -> String {
    static PATTERN: OnceLock<fancy_regex::Regex> = OnceLock::new();
    let pattern = PATTERN.get_or_init(|| fancy_regex::Regex::new(&format!("(?i)(?:{})", [
        r#"(?<![A-Za-z])[A-Za-z]:[\\/][^\s"'<>|]*"#,
        r#"\\\\[^\s"'<>|]+"#,
        r#"(?<![\w.:/~-])(?:~|/)(?:[\w.~ -]*[\w~-])?(?:/[^\s"'<>|/]+)+/?"#,
        r"\b(?:\d{1,3}\.){3}\d{1,3}(?::\d{1,5})?\b",
        r"\b[0-9a-f]{1,4}(?::[0-9a-f]{1,4})*::(?:[0-9a-f]{1,4}(?::[0-9a-f]{1,4})*)?\b",
        r"[\w.+-]+@[\w-]+(?:\.[\w-]+)+",
        r"\b(?=[0-9A-Fa-f]*\d)(?:[0-9A-Fa-f]{16}|[0-9A-Fa-f]{12})\b",
    ].join("|"))).unwrap());
    pattern.replace_all(text, "[hidden]").into_owned()
}

const AREAS: [(&str, &str); 7] = [("download", "Download"), ("upload", "Upload"), ("pairing", "Finding or pairing the PS5"),
    ("library", "Library: decrypt, encrypt, resign"), ("saveEditor", "Save Editor"), ("garlicsaves", "GarlicSaves"), ("other", "Something else")];

struct Problem { area: &'static str, text: String, errors: Vec<String>, log: bool, history: bool, tester: bool }

fn problem(value: &Value) -> Problem {
    let area = value.key("area").text();
    Problem {
        area: AREAS.iter().find(|known| known.0 == area).unwrap_or(&AREAS[6]).1,
        text: cut(value.key("text").text().replace("\r\n", "\n").replace('\r', "\n").trim(), 4000),
        errors: {
            let lines: Vec<String> = list(value.key("errors")).iter().map(|line| cut(line.text().trim(), 400)).filter(|line| !line.is_empty()).collect();
            lines[lines.len().saturating_sub(10)..].to_vec()
        },
        log: *value.key("includeLog") != Value::Bool(false),
        history: *value.key("includeHistory") != Value::Bool(false),
        tester: *value.key("tester") == Value::Bool(true),
    }
}

/// "Windows 10.0.26100", "macOS 15.1", "Linux 6.8.0"
pub fn system() -> String {
    let output = |program: &str, args: &[&str]| run(command(program).args(args), Duration::from_secs(5))
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string()).unwrap_or_default();
    if cfg!(windows) {
        let version = output("cmd.exe", &["/d", "/c", "ver"]);
        let number = version.split(|c: char| !c.is_ascii_digit() && c != '.').find(|part| part.contains('.')).unwrap_or("").to_string();
        format!("Windows {number}")
    } else if cfg!(target_os = "macos") {
        format!("macOS {}", output("sw_vers", &["-productVersion"]))
    } else {
        format!("Linux {}", crate::files::read_text("/proc/sys/kernel/osrelease").unwrap_or_default().trim())
    }
}

fn install(app: &Value) -> &str {
    if app.key("chromeos").truthy() { "Linux on ChromeOS" }
    else if app.key("portable").truthy() { "portable" }
    else if app.key("installKind").truthy() { app["installKind"].text() }
    else if app.key("packaged").truthy() { "installed" }
    else { "from source" }
}

fn arch() -> &'static str {
    crate::updates::arch()
}

/// The text to paste in a new issue.
pub fn summary(app: &Value, asked: &Value) -> String {
    let asked = problem(asked);
    let mut lines = vec![
        format!("GarlicTransfer Enhanced {}{}", app.key("version").text(), if app.key("portable").truthy() { " (portable)" } else { "" }),
        format!("System: {} ({})", system(), arch()),
        format!("While: {}", asked.area),
    ];
    if asked.tester {
        lines.push(format!("Tester mode: {} {}, {}", crate::updates::System::current().id(), arch(), install(app)));
    }
    lines.push(String::new());
    lines.push(if asked.text.is_empty() { "(Describe what happened here.)".into() } else { asked.text });
    if let Some(last) = asked.errors.last() {
        lines.extend([String::new(), "Last error in the log:".into(), last.clone()]);
    }
    redact(&lines.join("\n")) + "\n"
}

fn garlic_line(garlic: &Value) -> String {
    if garlic.is_null() {
        return "Not checked".into();
    }
    if garlic.key("error").truthy() {
        return format!("Not available ({})", garlic["error"].string());
    }
    let waiting = garlic.key("freeQueued");
    let free = garlic.key("freeQueueClosed").as_bool().map(|closed| {
        let state = if !closed { "open" } else if waiting == 0 { "closed (empty)" } else { "full" };
        format!(", free queue {state}{}", if waiting.is_null() { String::new() } else { format!(" ({waiting} waiting)") })
    }).unwrap_or_default();
    format!("{}: {} job(s) waiting, {} worker(s) online{free}", garlic.key("level").text(), garlic["queued"], garlic["workersOnline"])
}

fn network_lines() -> Vec<String> {
    let mut cards: Vec<(String, bool, bool)> = Vec::new();
    for (name, address, loopback) in console::addresses() {
        if loopback {
            continue;
        }
        let index = cards.iter().position(|card| card.0 == name).unwrap_or_else(|| { cards.push((name, false, false)); cards.len() - 1 });
        match address { IpAddr::V4(_) => cards[index].1 = true, IpAddr::V6(_) => cards[index].2 = true }
    }
    if cards.is_empty() {
        return vec!["No active network adapter".into()];
    }
    cards.into_iter().map(|(name, v4, v6)| format!("{name}: {}", match (v4, v6) { (true, true) => "IPv4 + IPv6", (true, _) => "IPv4", _ => "IPv6" })).collect()
}

pub struct Report<'a> {
    pub app: Value,
    pub settings: &'a Value,
    pub history: Vec<Value>,
    pub log: &'a str,
    pub previous_log: String,
    pub editor_log: String,
    pub problem: &'a Value,
    pub garlic: Value,
    pub python: String,
    pub network: Value,
}

impl Report<'_> {
    fn text(&self, asked: &Problem) -> String {
        let yes = |value: &Value| if value.truthy() { "yes" } else { "no" };
        let app = &self.app;
        let mut lines = vec!["GarlicTransfer Enhanced bug report".into(), format!("Created: {}", crate::files::iso_now()), String::new(),
            "[Problem]".into(), format!("While: {}", asked.area), "What happened:".into()];
        if asked.text.is_empty() {
            lines.push("  (not described)".into());
        }
        lines.extend(asked.text.lines().map(|line| format!("  {line}")));
        lines.extend([String::new(), "[Last errors in the activity log]".into()]);
        lines.extend(if asked.errors.is_empty() { vec!["none".into()] } else { asked.errors.clone() });
        lines.extend([String::new(), "[App]".into(), format!("Version: {}", app.key("version").text()),
            format!("Packaged: {}", yes(app.key("packaged"))), format!("Portable: {}", yes(app.key("portable")))]);
        if asked.tester {
            lines.push(format!("Tester mode: on ({})", install(app)));
        }
        let languages: Vec<&str> = list(app.key("systemLanguages")).iter().map(Js::text).collect();
        lines.extend([format!("Interface language: {}", app.key("language").text()), format!("Interface: {}", app.key("engine").text()),
            format!("Python: {}", self.python), String::new(), "[System]".into(), format!("OS: {} ({})", system(), arch()),
            format!("CPU threads: {}", std::thread::available_parallelism().map_or(0, usize::from)),
            format!("System languages: {}", languages.join(", ")), String::new(), "[Network]".into()]);
        lines.extend(network_lines());
        lines.extend([String::new(), "[Network check]".into()]);
        if list(&self.network).is_empty() {
            lines.push("not run in this session (Help → “The PS5 is not found?”)".into());
        }
        lines.extend(list(&self.network).iter().take(30).map(|item| format!("[{}] {}", item.key("state").text(), item.key("title").text())));
        lines.extend([String::new(), "[Settings]".into()]);
        for name in ["uiLanguage", "uiLayout", "youtubeMode", "useRemoteOracle", "rememberPairing", "preferIpv6", "hardware", "sourcePort",
            "dataPort", "discoveryPort", "jbFirmwareLimit"] {
            lines.push(format!("{name}: {}", self.settings.key(name)));
        }
        let remote = *self.settings.key("useRemoteOracle") != Value::Bool(false);
        lines.extend([String::new(), "[GarlicSaves]".into(),
            format!("Uses GarlicSaves workers: {}", if remote { "yes" } else { "no (local worker)" }), format!("Status: {}", garlic_line(&self.garlic)),
            String::new(), "[Last transfers]".into()]);
        if !asked.history {
            lines.push("not included".into());
        } else if self.history.is_empty() {
            lines.push("none".into());
        } else {
            lines.extend(self.history.iter().take(10).map(|entry| {
                let message = entry.key("message").text();
                format!("{} {} {} ({} save(s), {} s){}", entry.key("finished").text(), entry.key("kind").text(), entry.key("outcome").text(),
                    entry.key("count"), entry.key("seconds"), if message.is_empty() { String::new() } else { format!(": {message}") })
            }));
        }
        redact(&lines.join("\n")) + "\n"
    }

    pub fn zip(&self) -> Result<Vec<u8>> {
        let asked = problem(self.problem);
        let clean = |text: &str| redact(text).trim_end().to_string() + "\n";
        let mut parts = vec![("report.txt", self.text(&asked))];
        if asked.log {
            parts.push(("activity-log.txt", clean(self.log)));
            for (name, text) in [("previous-session.log", &self.previous_log), ("save-editor.log", &self.editor_log)] {
                if !text.is_empty() {
                    parts.push((name, clean(text)));
                }
            }
        }
        if asked.history {
            let history: Vec<Value> = self.history.iter()
                .map(|entry| crate::js::merge(entry, json!({ "message": redact(entry.key("message").text()) }))).collect();
            parts.push(("transfer-history.json", serde_json::to_string_pretty(&history)? + "\n"));
        }
        let mut archive = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, text) in parts {
            archive.start_file(name, zip::write::SimpleFileOptions::default())?;
            archive.write_all(text.as_bytes())?;
        }
        Ok(archive.finish()?.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_personal_details() {
        for (text, clean) in [
            (r"saved in C:\Users\someone\save.zip now", "saved in [hidden] now"),
            ("at 192.168.1.20:9022.", "at [hidden]."),
            ("fe80::1 and a@b.com", "[hidden] and [hidden]"),
            ("console 0123456789AB, 12 saves", "console [hidden], 12 saves"),
            ("/home/me/save done 3/4 at https://garlicsaves.com/x", "[hidden] done 3/4 at https://garlicsaves.com/x"),
        ] {
            assert_eq!(redact(text), clean);
        }
    }

    #[test]
    fn builds_the_report() {
        let app = json!({ "version": "0.6.0", "portable": true });
        let asked = json!({ "area": "upload", "text": "It stopped\nat 192.168.1.20", "errors": ["one", "two"], "includeHistory": false });
        assert!(summary(&app, &asked).ends_with("While: Upload\n\nIt stopped\nat [hidden]\n\nLast error in the log:\ntwo\n"));
        let report = Report { app, settings: &json!({ "useRemoteOracle": true }), history: vec![], log: "line", previous_log: "old".into(), editor_log: String::new(),
            problem: &asked, garlic: json!({ "level": "ok", "queued": 1, "workersOnline": 5, "freeQueueClosed": true, "freeQueued": 0 }), python: "3".into(), network: Value::Null };
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(report.zip().unwrap())).unwrap();
        let names: Vec<String> = archive.file_names().map(str::to_string).collect();
        assert_eq!(names, ["report.txt", "activity-log.txt", "previous-session.log"]);
        let text = std::io::read_to_string(archive.by_name("report.txt").unwrap()).unwrap();
        assert!(text.contains("free queue closed (empty) (0 waiting)") && text.contains("[Last transfers]\nnot included"));
    }
}
