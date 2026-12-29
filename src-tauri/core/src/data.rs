//! The tables of data/ and the names of the games, packed by build.rs: 8 MB of
//! text that take 1 in the app.
use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

static PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/data.pack"));

/// `text("save-editors/sekiro/items.json")`: unpacked at the first use.
pub fn text(name: &str) -> &'static str {
    static TABLES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLES.get_or_init(unpack).get(name).unwrap_or_else(|| panic!("{name} is not in the data of the app"))
}

fn unpack() -> HashMap<&'static str, &'static str> {
    let mut pack = String::new();
    brotli_decompressor::Decompressor::new(PACK, 1 << 16).read_to_string(&mut pack).expect("the data of the app is whole");
    // It stays until the app closes.
    let mut rest: &'static str = pack.leak();
    let mut next = || {
        let (size, after) = rest.split_once('\n')?;
        let (part, after) = after.split_at(size.parse().ok()?);
        rest = after;
        Some(part)
    };
    let mut tables = HashMap::new();
    while let (Some(name), Some(text)) = (next(), next()) {
        tables.insert(name, text);
    }
    tables
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_table_is_the_one_of_its_file() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        for name in ["texts.json", "skin_defaults.json", "save-editors/editors.json", "save-editors/bloodborne/upgrades.json"] {
            assert_eq!(super::text(name), std::fs::read_to_string(root.join(name)).unwrap(), "{name}");
        }
    }
}
