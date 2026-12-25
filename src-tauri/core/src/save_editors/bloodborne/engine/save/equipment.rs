//! Adding weapons and armor (insertion of 60-byte GA records).

use super::*;

impl SaveData {
    /// Adaptation of valentinoamato's f562c289 GA-slot insertion fix.
    /// Scan 4096 typed records, expand one 8-byte vacancy to 60 bytes, then
    /// reparse every shifted offset. Commit only after the candidate validates.
    pub fn add_experimental_equipment(
        &mut self,
        id: u32,
        is_armor: bool,
        location: Location,
    ) -> Result<Article, Error> {
        use crate::save_editors::bloodborne::engine::constants::*;
        let layout = crate::save_editors::bloodborne::engine::ga::scan_for_insertion(
            &self.file.bytes,
            self.file.offsets.username,
        )
        .map_err(Error::CustomError)?;
        let ga_offset = layout
            .empty
            .ok_or(Error::CustomError("ERROR: Equipment section is full."))?;
        let handle = layout.max_handle.checked_add(1).ok_or(Error::CustomError(
            "ERROR: No unique equipment code is available.",
        ))?;
        let empty = self
            .file
            .find_inv_empty_slot(location)
            .ok_or(Error::CustomError(
                "ERROR: No free destination slot is available.",
            ))?;
        let (_, article_type) = if is_armor {
            crate::save_editors::bloodborne::engine::inventory::get_info_armor(id, &self.file.resources_path)?
        } else {
            crate::save_editors::bloodborne::engine::inventory::get_info_weapon(id, &self.file.resources_path)?
        };
        let family: TypeFamily = article_type.into();
        if (is_armor && family != TypeFamily::Armor) || (!is_armor && family != TypeFamily::Weapon)
        {
            return Err(Error::CustomError("ERROR: Incompatible equipment family."));
        }
        let len = self.file.bytes.len();
        // As in Noxde 0.11.1, the 52 bytes pushed past the fixed save size are
        // dropped. They lie after every parsed section; in real saves they are
        // stale memory, not always zero, so requiring zeros refused most saves.
        if len < 52 || len - 52 <= self.file.offsets.lced_offset + 4 {
            return Err(Error::CustomError(
                "ERROR: Save is too short for equipment insertion.",
            ));
        }
        let first = (if is_armor { 0x9080_0000 } else { 0x8080_0000 }) | u32::from(handle);
        let second = if is_armor {
            (id & 0x00FF_FFFF) | 0x1000_0000
        } else {
            id
        };
        // Include unparsed inventory references in the collision check.
        for (start, end) in [
            self.file.offsets.inventory,
            self.file.offsets.storage,
            self.file.offsets.key_inventory,
        ] {
            for offset in (start..end).step_by(16) {
                if self.file.bytes.get(offset + 4..offset + 8)
                    == Some(first.to_le_bytes().as_slice())
                {
                    return Err(Error::CustomError(
                        "ERROR: Generated equipment code collides with an existing record.",
                    ));
                }
            }
        }
        let counters = match location {
            Location::Inventory => [
                USERNAME_TO_FIRST_INVENTORY_COUNTER,
                USERNAME_TO_SECOND_INVENTORY_COUNTER,
            ],
            Location::Storage => [
                USERNAME_TO_FIRST_STORAGE_COUNTER,
                USERNAME_TO_SECOND_STORAGE_COUNTER,
            ],
        };
        let mut file = self.file.clone();
        for relative in counters {
            let offset = file.offsets.username + relative;
            let value = u32::from_le_bytes(file.bytes[offset..offset + 4].try_into().unwrap())
                .checked_add(1)
                .ok_or(Error::CustomError("ERROR: Inventory counter overflow."))?;
            file.bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        file.bytes[empty..empty + 4].copy_from_slice(&first.to_le_bytes());
        file.bytes[empty + 4..empty + 8].copy_from_slice(&second.to_le_bytes());
        file.bytes[empty + 8..empty + 12].copy_from_slice(&1u32.to_le_bytes());
        // Using the slot that ends the list: number the next free slot, as the
        // game and Noxde do, so a second addition never reuses index 0.
        let next_index = empty + 12;
        let next_marker = [0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0];
        if file.bytes.get(next_index + 4..next_index + 16) == Some(next_marker.as_slice())
            && file.bytes[next_index..next_index + 4] == [0, 0, 0, 0]
            && file.bytes[empty - 4] != 0
        {
            file.bytes[next_index] = file.bytes[empty - 4].wrapping_add(1);
        }
        let mut block = [0u8; 60];
        block[..4].copy_from_slice(&first.to_le_bytes());
        block[4..8].copy_from_slice(&second.to_le_bytes());
        block[8..12].copy_from_slice(&200u32.to_le_bytes());
        block[16..20].copy_from_slice(&1u32.to_le_bytes());
        for slot in 0..5 {
            block[20 + slot * 8..24 + slot * 8].copy_from_slice(&[0, 0, 0, 0x80]);
        }
        file.bytes.splice(ga_offset..ga_offset + 8, block);
        file.bytes.truncate(len);
        file.offsets = crate::save_editors::bloodborne::engine::offsets::Offsets::build(&file.bytes)?;
        if file.offsets.username != self.file.offsets.username + 52 {
            return Err(Error::CustomError(
                "ERROR: Shifted save layout could not be verified.",
            ));
        }
        crate::save_editors::bloodborne::engine::ga::scan_for_insertion(&file.bytes, file.offsets.username)
            .map_err(Error::CustomError)?;
        let candidate = panic::catch_unwind(AssertUnwindSafe(|| Self::parse_file(file)))
            .map_err(|_| Error::CustomError("ERROR: Added equipment could not be reparsed."))??;
        candidate.validate_game_load_safety()?;
        let destination = match location {
            Location::Inventory => &candidate.inventory,
            Location::Storage => &candidate.storage,
        };
        let article = destination
            .articles
            .values()
            .flatten()
            .find(|item| item.first_part == first && item.second_part == second)
            .cloned()
            .ok_or(Error::CustomError(
                "ERROR: Added equipment could not be reparsed.",
            ))?;
        *self = candidate;
        Ok(article)
    }

    /// Experimental direct allocation for weapons and armor. The operation
    /// consumes only a fixed destination slot and a verified 60-byte garbage
    /// reservation in the equipment-slot area; it never shifts save data.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn add_direct_equipment(&mut self, id: u32, is_armor: bool) -> Result<Article, Error> {
        self.add_direct_equipment_at(id, is_armor, Location::Inventory)
    }

    /// Adds an equipment record to a specific supported destination. Callers
    /// must provide an explicit location so storage cannot silently fall back
    /// to the main inventory.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn add_direct_equipment_at(
        &mut self,
        id: u32,
        is_armor: bool,
        location: Location,
    ) -> Result<Article, Error> {
        let empty_slot = self
            .file
            .find_inv_empty_slot(location)
            .ok_or(match location {
                Location::Inventory => {
                    Error::CustomError("ERROR: No free inventory slot is available.")
                }
                Location::Storage => {
                    Error::CustomError("ERROR: No free storage slot is available.")
                }
            })?;

        let (info, article_type) = if is_armor {
            crate::save_editors::bloodborne::engine::inventory::get_info_armor(id, &self.file.resources_path)?
        } else {
            crate::save_editors::bloodborne::engine::inventory::get_info_weapon(id, &self.file.resources_path)?
        };
        let type_family: TypeFamily = article_type.into();
        if (is_armor && type_family != TypeFamily::Armor)
            || (!is_armor && type_family != TypeFamily::Weapon)
        {
            return Err(Error::CustomError(
                "ERROR: The requested catalogue entry has an incompatible equipment family.",
            ));
        }

        // Native records occupy exactly 60 bytes and are packed contiguously.
        // A 64-byte stride leaves four `FF` bytes between records; the supplied
        // PS4 crash saves prove that this malformed gap causes the game to fault
        // while loading multiple direct additions.
        const EQUIPMENT_BLOCK_SIZE: usize = 60;
        const EQUIPMENT_PREFIX_MASK: u32 = 0xFF80_0000;
        const EQUIPMENT_SUFFIX_MASK: u32 = 0x007F_FFFF;
        const WEAPON_PREFIX: u32 = 0x8080_0000;
        const ARMOR_PREFIX: u32 = 0x9080_0000;

        let is_reservation_byte = |offset: usize| {
            // The untouched garbage reservation alternates four zero bytes and
            // four `FF` bytes on eight-byte boundaries. A valid next record can
            // begin on either half of that pattern because native records are 60
            // bytes long, not 64-byte aligned.
            if offset % 8 < 4 {
                0x00
            } else {
                0xFF
            }
        };
        let slot_limit = self.file.offsets.username.saturating_sub(147);
        let referenced_pairs: HashSet<(u32, u32)> = [
            self.file.offsets.inventory,
            self.file.offsets.key_inventory,
            self.file.offsets.storage,
        ]
        .into_iter()
        .flat_map(|(start, end)| (start..end).step_by(16))
        .filter_map(|offset| {
            let first =
                u32::from_le_bytes(self.file.bytes[offset + 4..offset + 8].try_into().ok()?);
            let second =
                u32::from_le_bytes(self.file.bytes[offset + 8..offset + 12].try_into().ok()?);
            // This is the canonical reusable inventory marker used by
            // `find_inv_empty_slot`; it is the only pair that cannot reference an
            // existing article or upgrade.
            (first != 0 || second != u32::MAX).then_some((first, second))
        })
        .collect();
        let is_valid_slot_block = |offset: usize| {
            offset
                .checked_add(EQUIPMENT_BLOCK_SIZE)
                .is_some_and(|end| end <= slot_limit)
                && self.file.bytes[offset..offset + 8] != [0; 8]
                && self.file.bytes[offset + 16..offset + 20] == [1, 0, 0, 0]
                && (0..5).all(|slot| {
                    let start = offset + 20 + slot * 8;
                    let shape: [u8; 4] = self.file.bytes[start..start + 4].try_into().unwrap();
                    SlotShape::try_from(&shape).is_ok()
                })
        };

        // A structurally valid slot block can be owned by game state that is not
        // represented in the three inventory arrays. Never reclaim it merely
        // because this editor cannot currently resolve a raw inventory reference.
        // New equipment is permitted only in the explicit all-garbage reservation
        // immediately following the parser-confirmed equipment region.
        let after_last_block =
            self.file
                .offsets
                .equipped_gems
                .1
                .checked_add(1)
                .ok_or(Error::CustomError(
                    "ERROR: Equipment-slot boundary overflow.",
                ))?;
        let reservation_offset = after_last_block;
        let reservation_end =
            reservation_offset
                .checked_add(EQUIPMENT_BLOCK_SIZE)
                .ok_or(Error::CustomError(
                    "ERROR: Equipment-slot reservation overflow.",
                ))?;
        if reservation_end > slot_limit
            || !(reservation_offset..reservation_end)
                .all(|offset| self.file.bytes[offset] == is_reservation_byte(offset))
        {
            return Err(Error::CustomError(
                "ERROR: No explicit reserved equipment-slot block is available in this save.",
            ));
        }
        let block_offset = reservation_offset;

        // Use a monotonic code above every structurally valid equipment block and
        // every raw inventory reference, including records the editor cannot parse.
        // The low 23 bits are the suffix; bit 23 belongs to the equipment prefix.
        let mut used_codes: HashSet<u32> =
            referenced_pairs.iter().map(|(first, _)| *first).collect();
        let mut known_pairs = referenced_pairs.clone();
        for offset in
            self.file.offsets.equipped_gems.0..=slot_limit.saturating_sub(EQUIPMENT_BLOCK_SIZE)
        {
            if is_valid_slot_block(offset) {
                let first =
                    u32::from_le_bytes(self.file.bytes[offset..offset + 4].try_into().unwrap());
                let second =
                    u32::from_le_bytes(self.file.bytes[offset + 4..offset + 8].try_into().unwrap());
                used_codes.insert(first);
                known_pairs.insert((first, second));
            }
        }
        let highest_suffix = used_codes
            .iter()
            .filter_map(|code| {
                matches!(*code & EQUIPMENT_PREFIX_MASK, WEAPON_PREFIX | ARMOR_PREFIX)
                    .then_some(*code & EQUIPMENT_SUFFIX_MASK)
            })
            .max()
            .unwrap_or(0);
        let suffix = highest_suffix
            .checked_add(1)
            .filter(|suffix| *suffix != 0 && *suffix <= EQUIPMENT_SUFFIX_MASK)
            .ok_or(Error::CustomError(
                "ERROR: No unique equipment code is available.",
            ))?;
        let prefix = if is_armor {
            ARMOR_PREFIX
        } else {
            WEAPON_PREFIX
        };
        let first_part = prefix | suffix;
        let second_part = if is_armor {
            (id & 0x00FF_FFFF) | 0x1000_0000
        } else {
            id
        };
        if used_codes.contains(&first_part) || known_pairs.contains(&(first_part, second_part)) {
            return Err(Error::CustomError(
                "ERROR: Generated equipment code collides with an existing record.",
            ));
        }

        let username = self.file.offsets.username;
        let counter_offsets = match location {
            Location::Inventory => [
                username + crate::save_editors::bloodborne::engine::constants::USERNAME_TO_FIRST_INVENTORY_COUNTER,
                username + crate::save_editors::bloodborne::engine::constants::USERNAME_TO_SECOND_INVENTORY_COUNTER,
            ],
            Location::Storage => [
                username + crate::save_editors::bloodborne::engine::constants::USERNAME_TO_FIRST_STORAGE_COUNTER,
                username + crate::save_editors::bloodborne::engine::constants::USERNAME_TO_SECOND_STORAGE_COUNTER,
            ],
        };
        let next_counters: Vec<[u8; 4]> = counter_offsets
            .iter()
            .map(|offset| {
                u32::from_le_bytes(self.file.bytes[*offset..*offset + 4].try_into().unwrap())
                    .checked_add(1)
                    .ok_or(Error::CustomError("ERROR: Inventory counter overflow."))
                    .map(u32::to_le_bytes)
            })
            .collect::<Result<_, _>>()?;

        // Armor records require the native safe header value one. Weapon
        // records retain the header of a parsed native weapon of the same hand
        // category, avoiding a fabricated durability/state value.
        let initial_header = if is_armor {
            1u32
        } else {
            self.inventory
                .articles
                .values()
                .chain(self.storage.articles.values())
                .flat_map(|articles| articles.iter())
                .filter(|article| article.article_type == article_type)
                .find_map(|article| {
                    (self.file.offsets.equipped_gems.0
                        ..=slot_limit.saturating_sub(EQUIPMENT_BLOCK_SIZE))
                        .find(|offset| {
                            is_valid_slot_block(*offset)
                                && self.file.bytes[*offset..*offset + 4]
                                    == article.first_part.to_le_bytes()
                                && self.file.bytes[*offset + 4..*offset + 8]
                                    == article.second_part.to_le_bytes()
                        })
                        .map(|offset| {
                            u32::from_le_bytes(
                                self.file.bytes[offset + 8..offset + 12]
                                    .try_into()
                                    .expect("validated equipment header must contain four bytes"),
                            )
                        })
                })
                .ok_or(Error::CustomError(
                    "ERROR: No parsed native weapon template is available for this hand category.",
                ))?
        };

        let closed_shape: [u8; 4] = SlotShape::Closed.into();
        let mut block = [0u8; 60];
        block[0..4].copy_from_slice(&first_part.to_le_bytes());
        block[4..8].copy_from_slice(&second_part.to_le_bytes());
        block[8..12].copy_from_slice(&initial_header.to_le_bytes());
        block[16..20].copy_from_slice(&1u32.to_le_bytes());
        for slot in 0..5 {
            let start = 20 + slot * 8;
            block[start..start + 4].copy_from_slice(&closed_shape);
        }

        self.file.bytes[block_offset..block_offset + 60].copy_from_slice(&block);
        self.file.offsets.equipped_gems.1 =
            self.file.offsets.equipped_gems.1.max(block_offset + 59);
        self.file.bytes[empty_slot..empty_slot + 4].copy_from_slice(&first_part.to_le_bytes());
        self.file.bytes[empty_slot + 4..empty_slot + 8].copy_from_slice(&second_part.to_le_bytes());
        self.file.bytes[empty_slot + 8..empty_slot + 12].copy_from_slice(&1u32.to_le_bytes());
        for (offset, value) in counter_offsets.into_iter().zip(next_counters) {
            self.file.bytes[offset..offset + 4].copy_from_slice(&value);
        }

        let slots = (0..5)
            .map(|index| Slot {
                shape: SlotShape::Closed,
                gem: None,
                index,
            })
            .collect();
        let target_inventory = match location {
            Location::Inventory => &mut self.inventory,
            Location::Storage => &mut self.storage,
        };
        let articles = target_inventory.articles.entry(article_type).or_default();
        let article = Article {
            number: self.file.bytes[empty_slot - 4],
            id,
            first_part,
            second_part,
            amount: 1,
            info,
            article_type,
            type_family,
            slots: Some(slots),
            index: articles.len(),
        };
        articles.push(article.clone());
        Ok(article)
    }
}
