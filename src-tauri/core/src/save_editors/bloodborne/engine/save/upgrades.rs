//! Gem and Rune records: reuse, insertion, direct addition, transformation
//! and moves between the Inventory and the Storage.

use super::*;

impl SaveData {
    /// Collects all upgrade identifiers referenced by parsed inventory data and
    /// by raw equipment slots. A record in this set must never be reclaimed.
    fn referenced_upgrade_ids(&self) -> HashSet<u32> {
        let raw_slot_upgrade_ids: HashSet<u32> = (self.file.offsets.upgrades.1.saturating_sub(16)
            ..self.file.offsets.username.saturating_sub(163))
            .flat_map(|offset| {
                let block_id =
                    u64::from_le_bytes(self.file.bytes[offset..offset + 8].try_into().unwrap());
                if block_id == 0 {
                    return Vec::new();
                }
                let mut ids = Vec::new();
                for slot in 0..5 {
                    let start = offset + 20 + slot * 8;
                    let shape: [u8; 4] = self.file.bytes[start..start + 4].try_into().unwrap();
                    match SlotShape::try_from(&shape) {
                        Ok(SlotShape::Closed) => {}
                        Ok(_) => ids.push(u32::from_le_bytes(
                            self.file.bytes[start + 4..start + 8].try_into().unwrap(),
                        )),
                        Err(_) => return Vec::new(),
                    }
                }
                ids
            })
            .collect();

        // Inventory/Storage entries in the file count even if a view missed them.
        let raw_entry_ids: Vec<u32> = [
            self.file.offsets.inventory,
            self.file.offsets.storage,
            self.file.offsets.key_inventory,
        ]
        .into_iter()
        .flat_map(|(start, end)| (start..end).step_by(16))
        .filter_map(|offset| self.file.bytes.get(offset + 4..offset + 8))
        .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()))
        .filter(|id| id >> 24 == 0xC0)
        .collect();

        self.inventory
            .upgrades
            .values()
            .chain(self.storage.upgrades.values())
            .flat_map(|entries| entries.iter().map(|upgrade| upgrade.id))
            .chain(raw_slot_upgrade_ids)
            .chain(raw_entry_ids)
            .chain(
                self.inventory
                    .articles
                    .values()
                    .chain(self.storage.articles.values())
                    .flat_map(|entries| entries.iter())
                    .filter_map(|article| article.slots.as_ref())
                    .flat_map(|slots| slots.iter())
                    .filter_map(|slot| slot.gem.as_ref().map(|upgrade| upgrade.id)),
            )
            .collect()
    }

    /// Finds an already-parsed record not referenced from either destination
    /// nor by an equipped slot. This check deliberately does not expand the
    /// fixed upgrade section or write into the following character data.
    fn find_safe_unreferenced_upgrade_offset(&self) -> Option<usize> {
        let referenced_ids = self.referenced_upgrade_ids();
        (self.file.offsets.upgrades.0..self.file.offsets.upgrades.1)
            .step_by(40)
            .find(|offset| {
                let id =
                    u32::from_le_bytes(self.file.bytes[*offset..*offset + 4].try_into().unwrap());
                !referenced_ids.contains(&id)
            })
    }

    /// Reports whether this save has a verified reusable Gem/Rune record.
    /// A false result is a capacity condition, not a recoverable write error.
    pub fn has_safe_reusable_upgrade_record(&self) -> bool {
        self.find_safe_unreferenced_upgrade_offset().is_some()
    }

    pub fn safe_reusable_upgrade_record_count(&self) -> usize {
        let referenced_ids = self.referenced_upgrade_ids();
        (self.file.offsets.upgrades.0..self.file.offsets.upgrades.1)
            .step_by(40)
            .filter(|offset| {
                self.file
                    .bytes
                    .get(*offset..*offset + 4)
                    .and_then(|bytes| bytes.try_into().ok())
                    .map(u32::from_le_bytes)
                    .is_some_and(|id| !referenced_ids.contains(&id))
            })
            .count()
    }

    /// Item id for a new Gem: copied from a Gem of the same shape already in the
    /// save (so the name matches what the player knows), else a known default.
    fn gem_source_for_shape(&self, shape: u8) -> u32 {
        (self.file.offsets.upgrades.0..self.file.offsets.upgrades.1)
            .step_by(40)
            .filter_map(|offset| self.file.bytes.get(offset..offset + 40))
            .find(|record| {
                let source = u32::from_le_bytes(record[4..8].try_into().unwrap());
                record[8] == 0x01
                    && record[12] == shape
                    && source & 0x8000_0000 != 0
                    && !crate::save_editors::bloodborne::engine::upgrades::is_rune_source(source)
                    && !crate::save_editors::bloodborne::engine::upgrades::is_unnamed_gem_source(source)
                    // Plain drop/shop Gem ids only (ids above 1,000,000 are rare variants).
                    && (source & 0x7FFF_FFFF) < 1_000_000
            })
            .map(|record| u32::from_le_bytes(record[4..8].try_into().unwrap()))
            .unwrap_or_else(|| crate::save_editors::bloodborne::engine::upgrades::default_gem_source(shape))
    }

    /// Where a new 40-byte upgrade record can go: right after the Gem/Rune
    /// records (the parser and the game keep them first), taking the place of
    /// the first 8-byte vacancy that follows. Returns (insert at, vacancy, handle).
    fn upgrade_record_slot(&self) -> Result<(usize, usize, u16), Error> {
        let layout = crate::save_editors::bloodborne::engine::ga::scan_for_insertion(
            &self.file.bytes,
            self.file.offsets.username,
        )
        .map_err(Error::CustomError)?;
        let insert_at = self.file.offsets.upgrades.1 + 1;
        let vacancy = layout
            .empty
            .filter(|vacancy| *vacancy >= insert_at)
            .ok_or(Error::CustomError("ERROR: The Gem/Rune section is full."))?;
        let handle = layout.max_handle.checked_add(1).ok_or(Error::CustomError(
            "ERROR: No unique upgrade code is available.",
        ))?;
        Ok((insert_at, vacancy, handle))
    }

    /// True when a Gem or Rune can be added: a record nobody uses, or room for a new one.
    pub fn can_add_upgrade(&self) -> bool {
        self.has_safe_reusable_upgrade_record() || self.upgrade_record_slot().is_ok()
    }

    /// How many Gems/Runes can still be added (reusable records + free GA slots).
    pub fn addable_upgrade_count(&self) -> usize {
        let free_slots = self
            .upgrade_record_slot()
            .ok()
            .and_then(|_| {
                crate::save_editors::bloodborne::engine::ga::scan_for_insertion(
                    &self.file.bytes,
                    self.file.offsets.username,
                )
                .ok()
            })
            .map_or(0, |layout| layout.vacancies);
        self.safe_reusable_upgrade_record_count() + free_slots
    }

    /// Copy of the save with a new upgrade record (id written into `record`).
    /// The 40-byte record replaces an 8-byte vacancy, so everything after the
    /// Gem/Rune records moves by 32 bytes and the last 32 bytes of the file
    /// (past every parsed section) are dropped, as for added equipment.
    fn with_new_upgrade_record(&self, record: &mut [u8; 40]) -> Result<SaveData, Error> {
        const GROWTH: usize = 32;
        let (insert_at, vacancy, handle) = self.upgrade_record_slot()?;
        let id = 0xC080_0000 | u32::from(handle);
        let used = |bytes: &[u8]| bytes == id.to_le_bytes();
        let ga_collision = (self.file.offsets.upgrades.0..self.file.offsets.upgrades.1)
            .step_by(40)
            .any(|offset| used(&self.file.bytes[offset..offset + 4]));
        let reference_collision = [
            self.file.offsets.inventory,
            self.file.offsets.storage,
            self.file.offsets.key_inventory,
        ]
        .into_iter()
        .flat_map(|(start, end)| (start..end).step_by(16))
        .any(|offset| {
            self.file
                .bytes
                .get(offset + 4..offset + 8)
                .is_some_and(used)
        });
        if ga_collision || reference_collision {
            return Err(Error::CustomError(
                "ERROR: Generated upgrade code collides with an existing record.",
            ));
        }
        let len = self.file.bytes.len();
        if len < GROWTH || len - GROWTH <= self.file.offsets.lced_offset + 4 {
            return Err(Error::CustomError(
                "ERROR: Save is too short for a new upgrade record.",
            ));
        }
        record[..4].copy_from_slice(&id.to_le_bytes());
        let mut file = self.file.clone();
        file.bytes.drain(vacancy..vacancy + 8);
        file.bytes
            .splice(insert_at..insert_at, record.iter().copied());
        file.bytes.truncate(len);
        file.offsets = crate::save_editors::bloodborne::engine::offsets::Offsets::build(&file.bytes)?;
        if file.offsets.username != self.file.offsets.username + GROWTH
            || file.offsets.upgrades.1 != self.file.offsets.upgrades.1 + 40
        {
            return Err(Error::CustomError(
                "ERROR: Shifted save layout could not be verified.",
            ));
        }
        crate::save_editors::bloodborne::engine::ga::scan_for_insertion(&file.bytes, file.offsets.username)
            .map_err(Error::CustomError)?;
        panic::catch_unwind(AssertUnwindSafe(|| Self::parse_file(file))).map_err(|_| {
            Error::CustomError("ERROR: The new upgrade record could not be reparsed.")
        })?
    }

    /// Experimental direct allocation. A new upgrade is materialized only by
    /// reclaiming an unreferenced 40-byte Upgrade record that already exists
    /// inside the save. This deliberately refuses to grow or shift the opaque
    /// save layout, which would risk overwriting the slot and character blocks.
    #[cfg(test)]
    pub fn add_direct_upgrade(
        &mut self,
        upgrade_type: UpgradeType,
        shape: String,
        effect_ids: Vec<u32>,
        location: Location,
    ) -> Result<Upgrade, Error> {
        self.add_direct_upgrade_with(upgrade_type, shape, effect_ids, location, false)
    }

    /// `allow_unlisted`: also accept numbers outside the catalogue (cut or
    /// custom effects chosen by the user, Gems copied from another save).
    pub fn add_direct_upgrade_with(
        &mut self,
        upgrade_type: UpgradeType,
        shape: String,
        effect_ids: Vec<u32>,
        location: Location,
        allow_unlisted: bool,
    ) -> Result<Upgrade, Error> {
        const NO_EFFECT: u32 = u32::MAX;

        if effect_ids.is_empty() || effect_ids[0] == NO_EFFECT {
            return Err(Error::CustomError(
                "ERROR: A direct gem or rune requires a validated primary effect.",
            ));
        }

        let shape_number = match upgrade_type {
            UpgradeType::Gem => match shape.as_str() {
                "Radial" => 0x01,
                "Triangle" => 0x02,
                "Waning" => 0x04,
                "Circle" => 0x08,
                "Droplet" => 0x3F,
                _ => return Err(Error::CustomError("ERROR: Invalid gem shape.")),
            },
            UpgradeType::Rune => match shape.as_str() {
                "-" => 0x01,
                "Oath" => 0x02,
                _ => return Err(Error::CustomError("ERROR: Invalid rune type.")),
            },
        };

        let catalog: &Value = crate::save_editors::bloodborne::engine::catalogs::upgrades();
        let (primary_catalog, fallback_catalog) = match upgrade_type {
            UpgradeType::Gem => (&catalog["gemEffects"], &catalog["runeEffects"]),
            UpgradeType::Rune => (&catalog["runeEffects"], &catalog["gemEffects"]),
        };

        let mut normalized_effects = effect_ids;
        normalized_effects.truncate(6);
        normalized_effects.resize(6, NO_EFFECT);

        let mut effects = Vec::with_capacity(6);
        let mut first_info: Option<UpgradeInfo> = None;
        for effect_id in normalized_effects.iter().copied() {
            if effect_id == NO_EFFECT {
                effects.push((NO_EFFECT, String::from("No Effect")));
                continue;
            }

            let key = effect_id.to_string();
            let definition = if !primary_catalog[&key].is_null() {
                primary_catalog[&key].clone()
            } else {
                fallback_catalog[&key].clone()
            };
            let effect_info: UpgradeInfo = match serde_json::from_value(definition) {
                Ok(info) => info,
                Err(_) if allow_unlisted && effect_id != 0 => {
                    crate::save_editors::bloodborne::engine::effects::describe_unlisted(effect_id)
                        .unwrap_or_else(|| crate::save_editors::bloodborne::engine::effects::unknown_info(effect_id))
                }
                Err(_) => {
                    return Err(Error::CustomError(
                        "ERROR: The requested direct-upgrade effect is not validated.",
                    ))
                }
            };
            if first_info.is_none() {
                first_info = Some(effect_info.clone());
            }
            effects.push((effect_id, effect_info.effect));
        }
        let info = first_info.ok_or(Error::CustomError(
            "ERROR: A direct gem or rune requires a validated primary effect.",
        ))?;

        let source = match upgrade_type {
            // Runes may carry Gem effects (the game accepts them): the item id comes
            // from the first rune effect, or the Moon rune when there is none.
            UpgradeType::Rune => normalized_effects
                .iter()
                .find_map(|effect| crate::save_editors::bloodborne::engine::upgrades::rune_source_for_effect(*effect))
                .unwrap_or(0x8000_0000 | 100_001),
            UpgradeType::Gem => self.gem_source_for_shape(shape_number),
        };

        self.file
            .find_inv_empty_slot(location)
            .ok_or(Error::CustomError(
                "ERROR: The destination inventory has no safe reusable slot.",
            ))?;

        let mut record = [0u8; 40];
        record[4..8].copy_from_slice(&source.to_le_bytes());
        record[8] = match upgrade_type {
            UpgradeType::Gem => 0x01,
            UpgradeType::Rune => 0x02,
        };
        record[12] = shape_number;
        for (index, effect_id) in normalized_effects.iter().enumerate() {
            record[16 + index * 4..20 + index * 4].copy_from_slice(&effect_id.to_le_bytes());
        }

        // 1. Reuse a record nothing points to. 2. Otherwise give the record its own
        // GA slot, the way equipment is added.
        let mut candidate = match self.find_safe_unreferenced_upgrade_offset() {
            Some(offset) => {
                let mut candidate = self.clone();
                record[..4].copy_from_slice(&candidate.file.bytes[offset..offset + 4]);
                candidate.file.bytes[offset..offset + 40].copy_from_slice(&record);
                candidate
            }
            None => self.with_new_upgrade_record(&mut record)?,
        };
        let id = u32::from_le_bytes(record[..4].try_into().unwrap());

        let upgrade = Upgrade {
            number: 0,
            id,
            source,
            upgrade_type,
            shape,
            effects,
            info,
            index: 0,
        };
        let is_storage = location == Location::Storage;
        match location {
            Location::Inventory => {
                candidate
                    .inventory
                    .add_upgrade(&mut candidate.file, upgrade, false)?
            }
            Location::Storage => {
                candidate
                    .storage
                    .add_upgrade(&mut candidate.file, upgrade, is_storage)?
            }
        };

        // Commit only a save that reparses with the new upgrade in its destination.
        let file = candidate.file.clone();
        let reparsed = panic::catch_unwind(AssertUnwindSafe(|| Self::parse_file(file)))
            .map_err(|_| Error::CustomError("ERROR: Direct upgrade insertion failed."))??;
        reparsed.validate_game_load_safety()?;
        let inserted = match location {
            Location::Inventory => &reparsed.inventory,
            Location::Storage => &reparsed.storage,
        }
        .upgrades
        .get(&upgrade_type)
        .and_then(|entries| entries.iter().find(|entry| entry.id == id))
        .cloned()
        .ok_or(Error::CustomError(
            "ERROR: Direct upgrade insertion failed.",
        ))?;
        *self = reparsed;

        Ok(inserted)
    }

    pub fn transform_upgrade(
        &mut self,
        upgrade_type: UpgradeType,
        upgrade_index: usize,
        location: Location,
    ) -> Result<Upgrade, Error> {
        let (inventory, file) = match location {
            Location::Inventory => (&mut self.inventory, &mut self.file),
            Location::Storage => (&mut self.storage, &mut self.file),
        };

        let source_upgrades =
            inventory
                .upgrades
                .get_mut(&upgrade_type)
                .ok_or(Error::CustomError(
                    "The selected upgrade type was not found.",
                ))?;
        let upgrade = source_upgrades
            .get_mut(upgrade_index)
            .ok_or(Error::CustomError("The selected upgrade was not found."))?;

        upgrade.transform(file)?;
        let destination_type = upgrade.upgrade_type;
        let mut transformed = source_upgrades.remove(upgrade_index);
        for (index, entry) in source_upgrades.iter_mut().enumerate() {
            entry.index = index;
        }

        let destination_upgrades = inventory.upgrades.entry(destination_type).or_default();
        transformed.index = destination_upgrades.len();
        destination_upgrades.push(transformed.clone());

        Ok(transformed)
    }

    /// Moves several Gems or Runes between Inventory and Storage (F6).
    /// Indices refer to the source list; they are processed from the highest so
    /// earlier indices stay valid. Callers run this on a copy of the save.
    pub fn move_upgrades(
        &mut self,
        upgrade_type: UpgradeType,
        mut indices: Vec<usize>,
        from: Location,
    ) -> Result<usize, Error> {
        indices.sort_unstable_by(|a, b| b.cmp(a));
        indices.dedup();
        let destination = match from {
            Location::Inventory => Location::Storage,
            Location::Storage => Location::Inventory,
        };
        if indices.is_empty() {
            return Ok(0);
        }
        if self.file.count_inv_empty_slots(destination) < indices.len() {
            return Err(Error::CustomError(
                "ERROR: Not enough free slots at the destination.",
            ));
        }
        for &index in &indices {
            self.move_upgrade(upgrade_type, index, from)?;
        }
        Ok(indices.len())
    }

    pub fn move_upgrade(
        &mut self,
        upgrade_type: UpgradeType,
        upgrade_index: usize,
        from: Location,
    ) -> Result<(), Error> {
        let destination = match from {
            Location::Inventory => Location::Storage,
            Location::Storage => Location::Inventory,
        };
        self.file
            .find_inv_empty_slot(destination)
            .ok_or(Error::CustomError(
                "ERROR: The destination inventory has no safe reusable slot.",
            ))?;

        match from {
            Location::Inventory => {
                let upgrade = self.inventory.remove_upgrade(
                    &mut self.file,
                    upgrade_type,
                    upgrade_index,
                    false,
                )?;
                self.storage.add_upgrade(&mut self.file, upgrade, true)?;
            }
            Location::Storage => {
                let upgrade = self.storage.remove_upgrade(
                    &mut self.file,
                    upgrade_type,
                    upgrade_index,
                    true,
                )?;
                self.inventory.add_upgrade(&mut self.file, upgrade, false)?;
            }
        };
        Ok(())
    }
}
