//! The tables of the save editors and the texts of the app (data/**/*.json) are
//! 3 MB of text: they go into the app as one small block (src/data.rs).
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

fn tables(folder: &Path, found: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            tables(&path, found);
        } else if path.extension().is_some_and(|end| end == "json") {
            found.push(path);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=data");
    println!("cargo:rerun-if-changed=build.rs");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let mut found = Vec::new();
    tables(&root, &mut found);
    // The names of the games, which the Android app reads as they are (gzip).
    let titles = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/titles.tsv.gz");
    println!("cargo:rerun-if-changed={}", titles.display());
    let mut names = Vec::new();
    flate2::read::GzDecoder::new(std::fs::File::open(titles).unwrap()).read_to_end(&mut names).unwrap();
    // Name and text of each table, each one after a line with its size.
    let mut pack = Vec::new();
    let mut add = |name: &str, text: &[u8]| {
        for part in [name.as_bytes(), text] {
            pack.extend(format!("{}\n", part.len()).into_bytes());
            pack.extend(part);
        }
    };
    for path in found {
        let name = path.strip_prefix(&root).unwrap().components().map(|part| part.as_os_str().to_str().unwrap()).collect::<Vec<_>>().join("/");
        add(&name, &std::fs::read(&path).unwrap());
    }
    add("titles.tsv", &names);
    let quality = if std::env::var("PROFILE").is_ok_and(|profile| profile == "release") { 11 } else { 4 };
    let mut small = Vec::new();
    brotli::CompressorWriter::new(&mut small, 1 << 16, quality, 24).write_all(&pack).unwrap();
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("data.pack"), small).unwrap();
}
