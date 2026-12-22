//! Game names by title ID (data/PS5_Titles.tsv.gz and PS4_Titles.tsv.gz).
use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

fn load(text: &mut String, data: &[u8]) {
    flate2::read::GzDecoder::new(data).read_to_string(text).expect("the title lists are valid");
}

fn titles() -> &'static HashMap<String, String> {
    static TITLES: OnceLock<HashMap<String, String>> = OnceLock::new();
    TITLES.get_or_init(|| {
        let mut titles = HashMap::new();
        for data in [&include_bytes!("../../../data/PS5_Titles.tsv.gz")[..], &include_bytes!("../../../data/PS4_Titles.tsv.gz")[..]] {
            let mut text = String::new();
            load(&mut text, data);
            for line in text.lines().skip(1) {
                let mut cells = line.split('\t');
                if let (Some(id), Some(name)) = (cells.next(), cells.nth(1)) {
                    if !id.is_empty() && !name.is_empty() {
                        titles.insert(id.split('_').next().unwrap_or(id).to_uppercase(), name.to_string());
                    }
                }
            }
        }
        titles
    })
}

pub fn title_name(id: &str) -> String {
    titles().get(&id.to_uppercase()).cloned().unwrap_or("Unknown title".into())
}
