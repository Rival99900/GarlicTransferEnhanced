//! Grand Theft Auto VI, PS5 saves (SARC0000 to SARC0014, and memory.dat for
//! the Autosave).
//!
//! Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage)
//! Its engine is in Python: poc/gta6 keeps it, and turns what it reads into the
//! page of this app. Here: the program that runs it, and the files of a save.
use crate::error::Result;
use crate::js::{list, Js};
use crate::python::Python;
use crate::temp::Temp;
use crate::{bail, files};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// The Python of the app, and the key file the player chose.
struct Backend { python: Arc<Python>, keys: PathBuf }

static BACKEND: Mutex<Option<Backend>> = Mutex::new(None);

/// The app says which Python to use before each command of the page.
pub fn use_python(python: &Arc<Python>, data: &Path) {
    *BACKEND.lock().unwrap() = Some(Backend { python: python.clone(), keys: data.join("save-editor").join("gta6-keys.json") });
}

/// The command line and the tests: the poc folder of the sources.
fn backend() -> (Arc<Python>, PathBuf) {
    if let Some(backend) = &*BACKEND.lock().unwrap() {
        return (backend.python.clone(), backend.keys.clone());
    }
    static SOURCES: OnceLock<Arc<Python>> = OnceLock::new();
    let python = SOURCES.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        Arc::new(Python::new(root.clone(), root, Arc::new(Temp::new(std::env::temp_dir()))))
    });
    (python.clone(), std::env::var_os("GTE_GTA6_KEYS").map(PathBuf::from).unwrap_or_default())
}

fn run(command: &str, target: &Path, input: Option<&str>) -> Result {
    let (python, keys) = backend();
    python.gta6(&[command, &files::text(target), &files::text(keys)], input)
}

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    name.strip_prefix("sarc").is_some_and(|number| number.len() == 4 && number.bytes().all(|byte| byte.is_ascii_digit()))
}

pub fn inspect(target: &Path) -> Result {
    run("inspect", target, None)
}

pub fn apply(target: &Path, changes: &Value) -> Result {
    run("apply", target, Some(&changes.to_string()))
}

pub fn catalog() -> Value {
    static ITEMS: OnceLock<Value> = OnceLock::new();
    if let Some(items) = ITEMS.get() {
        return items.clone();
    }
    match run("catalog", Path::new(""), None) {
        Ok(items) => ITEMS.get_or_init(|| items).clone(),
        Err(_) => Value::Null,
    }
}

/// Keeps the four values of a key file: only the saves still encrypted by the game need them.
pub fn keep_keys(source: &Path) -> Result {
    run("keys", source, None)
}

/// The save an edit writes, and the container GarlicSaves encrypts it with.
pub fn files_of(target: &Path) -> Result<Vec<PathBuf>> {
    let file = if files::is_file(target) { target.to_path_buf() } else {
        let read = inspect(target)?;
        if list(&read["characters"]).is_empty() { bail!("No GTA VI save here."); }
        PathBuf::from(read["target"].text())
    };
    let container = file.with_file_name("chives.dat");
    Ok(if files::is_file(&container) && container != file { vec![file, container] } else { vec![file] })
}
