//! Silent Hill 2 (the remake) and Silent Hill f.
//!
//! GarlicTransfer Enhanced's own editors: the formats were read in real saves.
//! Both are Unreal Engine saves; Silent Hill 2 packs its own with zlib.
pub mod f;
pub mod two;

pub fn is_save(name: &str) -> bool { two::is_save(name) || f::is_save(name) }

/// The ratios and the numbers a player reads: "100 %"
const WHOLE: i64 = 100;
