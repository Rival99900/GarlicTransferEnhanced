use super::{enums::Error, file::FileData};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Username {
    pub string: String,
}

impl Username {
    pub fn try_build(file_data: &FileData) -> Result<Username, Error> {
        let start = file_data
            .offsets
            .username
            .checked_add(1)
            .ok_or(Error::CustomError("Save username offset overflow."))?;
        let end = start
            .checked_add(32)
            .ok_or(Error::CustomError("Save username range overflow."))?;
        let username_bytes = file_data.bytes.get(start..end).ok_or(Error::CustomError(
            "Save username data is outside the file.",
        ))?;
        let mut chars: Vec<char> = Vec::with_capacity(16);
        username_bytes
            .iter()
            .step_by(2)
            .take_while(|&c| *c != 0)
            .for_each(|c| chars.push(*c as char));
        Ok(Username {
            string: chars.into_iter().collect(),
        })
    }

    #[cfg(test)]
    pub fn build(file_data: &FileData) -> Username {
        Self::try_build(file_data).expect("Username::build requires a validated save")
    }

    pub fn set(&mut self, file_data: &mut FileData, username: String) -> Result<(), Error> {
        if !(1..=16).contains(&username.len()) {
            return Err(Error::CustomError(
                "The new username must have between 1 and 16 characters.",
            ));
        }
        let start = file_data.offsets.username + 1;
        let username_bytes = username.as_bytes();
        for (i, j) in (start..start + 31).step_by(2).enumerate() {
            file_data.bytes[j] = match username_bytes.get(i) {
                Some(b) => *b,
                None => 0,
            };
        }
        self.string = username;
        Ok(())
    }
}

