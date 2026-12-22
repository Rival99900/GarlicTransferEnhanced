//! One log file per launch in <data>/logs, so a crash leaves a trace.
use crate::error::Result;
use crate::files;
use crate::js::Js;
use serde_json::{json, Value};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const KEEP: usize = 10;
const MAX_BYTES: usize = 5 * 1024 * 1024;
const START: &str = "== GarlicTransfer Enhanced session started";
const END: &str = "== Session closed normally";

pub struct SessionLog {
    pub folder: PathBuf,
    file: PathBuf,
    /// The log of the launch before, and whether it ended without closing.
    pub previous: Option<(PathBuf, bool)>,
    state: Mutex<(usize, bool)>,
}

/// session-20261222-101500.log, or with a number after it.
fn log_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("session-").and_then(|rest| rest.strip_suffix(".log")) else { return false };
    let parts: Vec<&str> = rest.split('-').collect();
    matches!(parts.len(), 2 | 3) && parts[0].len() == 8 && parts[1].len() == 6
        && parts.iter().all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Newest first.
fn logs(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = files::entries(folder).unwrap_or_default().into_iter()
        .filter(|entry| log_name(&entry.name)).map(|entry| entry.path).collect();
    // "-2.log" comes after ".log" of the same second.
    found.sort_by_key(|path| std::cmp::Reverse(files::name_of(path).trim_end_matches(".log").to_string()));
    found
}

fn line_text(kind: &str, detail: &Value) -> String {
    let message = detail.key("message").string();
    match kind {
        "log" => message,
        "status" | "crash" => format!("[{kind}] {message}"),
        "error" => format!("[error] {}", if message.is_empty() { detail.key("error").string() } else { message }),
        "done" => format!("[done] {}", if message.is_empty() { "finished".into() } else { message }),
        _ => String::new(),
    }
}

fn clock() -> String {
    chrono::Local::now().format("%H:%M:%S").to_string()
}

impl SessionLog {
    pub fn open(folder: PathBuf, version: &str) -> Result<Self> {
        files::make_folder(&folder)?;
        let previous = logs(&folder).into_iter().next().map(|file| {
            let closed = files::read_text(&file).unwrap_or_default().trim_end().lines().last().is_some_and(|line| line.starts_with(END));
            (file, !closed)
        });
        let stamp = chrono::Local::now().format("session-%Y%m%d-%H%M%S").to_string();
        let mut file = folder.join(format!("{stamp}.log"));
        for number in 2.. {
            if !file.exists() {
                break;
            }
            file = folder.join(format!("{stamp}-{number}.log"));
        }
        let log = Self { folder, file, previous, state: Mutex::new((0, false)) };
        log.raw(&format!("{START} {} (version {version})\n", files::iso_now()));
        for old in logs(&log.folder).into_iter().skip(KEEP) {
            let _ = std::fs::remove_file(old);
        }
        Ok(log)
    }

    /// A full or read-only disk must not stop a transfer: errors are ignored.
    fn raw(&self, text: &str) {
        let _ = std::fs::OpenOptions::new().append(true).create(true).open(&self.file)
            .and_then(|mut file| file.write_all(text.as_bytes()));
    }

    pub fn write(&self, kind: &str, detail: &Value) {
        let text = line_text(kind, detail);
        let mut state = self.state.lock().unwrap();
        if text.is_empty() || state.1 {
            return;
        }
        let line = format!("{} {}\n", clock(), text.replace("\r\n", "\n").replace('\n', "\n         "));
        state.0 += line.len();
        if state.0 > MAX_BYTES {
            state.1 = true;
            self.raw(&format!("{} [log] This file reached 5 MB; the rest of the session is only in the window.\n", clock()));
        } else {
            self.raw(&line);
        }
    }

    pub fn close(&self) {
        self.raw(&format!("{END} {}\n", files::iso_now()));
        self.state.lock().unwrap().1 = true;
    }

    pub fn previous_session(&self) -> Value {
        self.previous.as_ref().map_or(Value::Null, |(file, crashed)| json!({ "name": files::name_of(file), "crashed": crashed }))
    }
}

/// The last two million bytes of a log.
pub fn tail(file: &Path) -> String {
    let read = || -> std::io::Result<Vec<u8>> {
        let mut file = std::fs::File::open(file)?;
        let size = file.metadata()?.len();
        file.seek(SeekFrom::Start(size.saturating_sub(2_000_000)))?;
        let mut data = Vec::new();
        file.read_to_end(&mut data)?;
        Ok(data)
    };
    read().map(|data| String::from_utf8_lossy(&data).into_owned()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_whether_the_last_launch_ended_well() {
        let folder = files::temporary_folder(&std::env::temp_dir(), "gte-log-").unwrap();
        let first = SessionLog::open(folder.clone(), "1").unwrap();
        assert!(first.previous.is_none());
        first.write("status", &json!({ "message": "one\ntwo" }));
        let second = SessionLog::open(folder.clone(), "1").unwrap();
        assert_eq!(second.previous_session()["crashed"], true);
        assert!(tail(&second.previous.as_ref().unwrap().0).contains("[status] one\n         two"));
        second.close();
        assert_eq!(SessionLog::open(folder.clone(), "1").unwrap().previous_session()["crashed"], false);
        files::remove_tree(&folder).unwrap();
    }
}
