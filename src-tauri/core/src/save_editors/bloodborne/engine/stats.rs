use serde::{Deserialize, Serialize};

use super::{enums::Error, file::FileData};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Stat {
    pub name: String,
    pub rel_offset: isize,
    pub length: usize,
    pub times: usize,
    pub value: u32,
}

impl Stat {
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn edit(&mut self, value: u32, file: &mut FileData) {
        //Updates the stat value and saves it in a FileData instance
        self.value = value;
        file.edit(self.rel_offset, self.length, self.times, self.value);
    }
}

pub fn new(file: &FileData) -> Result<Vec<Stat>, Error> {
    let offsets_str = include_str!("../../../../data/save-editors/bloodborne/offsets.json");

    // The bundled schema is static, but keep the failure controlled if it is
    // ever damaged in a future package.
    let mut stats: Vec<Stat> = serde_json::from_str(offsets_str)
        .map_err(|_| Error::CustomError("Failed to parse the bundled statistics schema."))?;
    for stat in &mut stats {
        stat.value = file.get_number(stat.rel_offset, stat.length)?;
    }

    Ok(stats)
}

