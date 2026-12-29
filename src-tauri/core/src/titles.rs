//! Game names by title ID (data/titles.tsv.gz, made by scripts/compress-titles.cjs).
use std::collections::HashMap;
use std::sync::OnceLock;

fn titles() -> &'static HashMap<&'static str, &'static str> {
    static TITLES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TITLES.get_or_init(|| crate::data::text("titles.tsv").lines().filter_map(|line| line.split_once('\t')).collect())
}

pub fn title_name(id: &str) -> String {
    titles().get(id.to_uppercase().as_str()).copied().unwrap_or("Unknown title").into()
}
