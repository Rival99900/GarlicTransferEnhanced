//! What changes from one Assassin's Creed to the next.
use super::tree::{key, Tree};
use std::io::Read;
use std::sync::OnceLock;

/// How a game keeps what the hero has.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Era {
    /// A bag for each kind of thing (the first games, up to Syndicate).
    Bags,
    /// One list of items with their level and their number (Origins to Mirage).
    Items,
    /// The same list, item by item with a number of its own (Shadows, Resynced).
    Pool,
}

pub struct Title {
    pub id: &'static str,
    pub name: &'static str,
    pub version: std::ops::RangeInclusive<u32>,
    pub era: Era,
    /// The start of the names of its files, when they have one of their own.
    pub files: &'static [&'static str],
    /// (number of the character, name); the first one is the hero when none is found.
    pub heroes: &'static [(u64, &'static str)],
    names: &'static str,
    /// What a complete game holds: missions, items, skills and challenges.
    complete: &'static [u8],
    pub first: bool,
}

macro_rules! complete { ($name:literal) => { include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/data/save-editors/assassins-creed/", $name, ".br")) }; }

pub static TITLES: [Title; 16] = [
    Title { id: "assassins-creed-2", name: "Assassin's Creed II", version: 17..=17, era: Era::Bags, files: &["AC2"], heroes: &[(0, "Ezio")], names: "2", complete: complete!("2"), first: true },
    Title { id: "assassins-creed-brotherhood", name: "Assassin's Creed Brotherhood", version: 22..=22, era: Era::Bags, files: &["ACB"], heroes: &[(5, "Ezio")], names: "brotherhood", complete: complete!("brotherhood"), first: true },
    Title { id: "assassins-creed-revelations", name: "Assassin's Creed Revelations", version: 22..=22, era: Era::Bags, files: &["ACR"], heroes: &[(18, "Ezio")], names: "revelations", complete: complete!("revelations"), first: true },
    Title { id: "assassins-creed-3", name: "Assassin's Creed III Remastered", version: 33..=33, era: Era::Bags, files: &["AC3"], heroes: &[(0x5_f12e_5763, "Connor")], names: "", complete: complete!("3"), first: true },
    Title { id: "assassins-creed-liberation", name: "Assassin's Creed Liberation Remastered", version: 33..=33, era: Era::Bags, files: &["ACL"], heroes: &[(0, "Aveline")], names: "", complete: complete!("liberation"), first: true },
    Title { id: "assassins-creed-4", name: "Assassin's Creed IV Black Flag", version: 35..=35, era: Era::Bags, files: &["AC4"], heroes: &[(0x5_fd63_8903, "Edward Kenway")], names: "", complete: complete!("black-flag"), first: false },
    Title { id: "assassins-creed-rogue", name: "Assassin's Creed Rogue Remastered", version: 35..=35, era: Era::Bags, files: &[], heroes: &[(0xf_94d0_2ba9, "Shay Cormac")], names: "", complete: complete!("rogue"), first: false },
    Title { id: "assassins-creed-unity", name: "Assassin's Creed Unity", version: 42..=42, era: Era::Bags, files: &[], heroes: &[(0x2_59a0_8c20, "Arno Dorian")], names: "", complete: complete!("unity"), first: false },
    Title { id: "assassins-creed-syndicate", name: "Assassin's Creed Syndicate", version: 42..=42, era: Era::Bags, files: &["AC6"], heroes: &[(0x43_e0b8_8bf8, "Frye twin 1"), (0x48_52ab_137a, "Frye twin 2"), (0x4c_7e62_a5f1, "Jack the Ripper: hero 1"), (0x4c_7e62_a5f0, "Jack the Ripper: hero 2")], names: "", complete: complete!("syndicate"), first: false },
    Title { id: "assassins-creed-origins", name: "Assassin's Creed Origins", version: 44..=44, era: Era::Items, files: &[], heroes: &[(0x2_59a0_8c20, "Bayek")], names: "origins", complete: complete!("origins"), first: false },
    Title { id: "assassins-creed-odyssey", name: "Assassin's Creed Odyssey", version: 49..=49, era: Era::Items, files: &["ManualSave", "AutoSave", "QuickSave"], heroes: &[(0x122_f9f0_799d, "Eagle Bearer")], names: "odyssey", complete: complete!("odyssey"), first: false },
    Title { id: "assassins-creed-valhalla", name: "Assassin's Creed Valhalla", version: 52..=52, era: Era::Items, files: &["ManualSave", "AutoSave", "QuickSave", "EpisodeSave"], heroes: &[(0x193_2a82_ace5, "Eivor"), (0x1bf_823b_2d0f, "Eivor in the visions"), (0x1e2_6d5b_afb1, "Odin (The Forgotten Saga)")], names: "valhalla", complete: complete!("valhalla"), first: false },
    Title { id: "assassins-creed-mirage", name: "Assassin's Creed Mirage", version: 52..=52, era: Era::Items, files: &["ManualSave", "AutoSave", "QuickSave"], heroes: &[(0x1e5_5957_200c, "Basim")], names: "mirage", complete: complete!("mirage"), first: false },
    Title { id: "assassins-creed-shadows", name: "Assassin's Creed Shadows", version: 54..=54, era: Era::Pool, files: &["ManualSave", "AutoSave", "QuickSave"], heroes: &[(0x1ea_e718_1e5a, "Naoe"), (0x1f0_f1e2_0b06, "Yasuke")], names: "shadows", complete: complete!("shadows"), first: false },
    Title { id: "assassins-creed-black-flag-resynced", name: "Assassin's Creed Black Flag Resynced", version: 54..=54, era: Era::Pool, files: &["ManualSave", "AutoSave", "QuickSave"], heroes: &[(0x20d_0fa9_21e1, "Edward Kenway")], names: "black-flag-resynced", complete: complete!("black-flag-resynced"), first: false },
    // Fenyx, then the heroes of the challenges and of the three expansions.
    Title { id: "immortals-fenyx-rising", name: "Immortals Fenyx Rising", version: 54..=54, era: Era::Items, files: &["ManualSave", "AutoSave", "QuickSave"], heroes: &[(0x1b7_8adc_d0a7, "Fenyx"), (0x1cc_8757_c86b, "Fenyx (A New God)"), (0x1cc_6c54_24bd, "Hero of the second expansion"), (0x1cc_3222_cc8b, "Hero of the third expansion")], names: "immortals", complete: complete!("immortals"), first: false },
];

impl Title {
    fn index(&self) -> usize {
        TITLES.iter().position(|title| title.id == self.id).unwrap_or(0)
    }

    /// The parts of a complete game, in the same layout as a save.
    pub fn complete(&self) -> &'static Tree {
        static READ: [OnceLock<Tree>; 16] = [const { OnceLock::new() }; 16];
        READ[self.index()].get_or_init(|| {
            let mut data = Vec::new();
            brotli_decompressor::Decompressor::new(self.complete, 1 << 16).read_to_end(&mut data).expect("the data of the app is whole");
            Tree::read(data, 26, self.first)
        })
    }

    /// (category, [(number, name)])
    pub fn names(&self) -> &'static [(String, Vec<(u64, String)>)] {
        static READ: [OnceLock<Vec<(String, Vec<(u64, String)>)>>; 16] = [const { OnceLock::new() }; 16];
        READ[self.index()].get_or_init(|| if self.names.is_empty() { super::bags::numbered(self) } else {
            let table: serde_json::Value = serde_json::from_str(crate::data::text(&format!("save-editors/assassins-creed/{}.json", self.names))).expect("the tables of the editors are valid");
            table.as_object().into_iter().flatten().map(|(category, rows)| {
                let rows = crate::js::list(rows).iter().filter_map(|row| Some((u64::from_str_radix(row[0].as_str()?, 16).ok()?, row[1].as_str()?.to_string())));
                (category.clone(), rows.collect())
            }).collect()
        })
    }

    pub fn name_of(&self, id: u64) -> Option<(&'static str, &'static str)> {
        static INDEX: [OnceLock<std::collections::HashMap<u64, (&'static str, &'static str)>>; 16] = [const { OnceLock::new() }; 16];
        INDEX[self.index()].get_or_init(|| self.names().iter().flat_map(|(category, rows)| rows.iter().map(move |(id, name)| (*id, (category.as_str(), name.as_str())))).collect()).get(&id).copied()
    }
}

/// The bags of the first games: (name in the save, name shown, what is counted)
pub const BAGS: [(u32, &str); 62] = [
    (key("InvItem_Money"), "Money"), (key("InvItem_SmokeBomb"), "Smoke bombs"), (key("InvItem_HealthObject"), "Medicine"), (key("InvItem_Knives"), "Throwing knives"), (key("InvItem_GunBullet"), "Bullets"), (key("InvItem_Poison"), "Poison"),
    (key("InvItem_Crossbow"), "Crossbow bolts"), (key("InvItem_Parachutes"), "Parachutes"), (key("InvItem_MusketBullet"), "Cartridges"), (key("InvItem_Arrows"), "Arrows"), (key("InvItem_RopeDarts"), "Rope darts"), (key("InvItem_TripMine"), "Trip mines"),
    (key("InvItem_Snare"), "Snares"), (key("InvItem_DisguiseBomb"), "Smoke disguises"), (key("InvItem_FastPoisonDart"), "Poison darts"), (key("InvItem_BlowpipeSleepDart"), "Sleep darts"), (key("InvItem_BlowpipeBerserkDart"), "Berserk darts"),
    (key("InvItem_AirRifleGrenade"), "Air rifle grenades"), (key("InvItem_Crew"), "Crew"), (key("InvItem_MortarShot"), "Mortar shots"), (key("InvItem_HeavyShot"), "Heavy shots"), (key("InvItem_BurningOil"), "Burning oil"), (key("InvItem_Harpoon"), "Harpoons"),
    (key("InvItem_Cloth"), "Cloth"), (key("InvItem_Metal"), "Metal"), (key("InvItem_Rum"), "Rum"), (key("InvItem_Sugar"), "Sugar"), (key("InvItem_Wood"), "Wood"), (key("InvItem_Stone"), "Stone"), (key("InvItem_Tobacco"), "Tobacco"),
    (key("InvItem_CreedPoints"), "Creed points"), (key("InvItem_MoneyPouch"), "Money pouches"), (key("InvItem_CherryBomb"), "Cherry bombs"), (key("InvItem_StunGrenade"), "Stun grenades"), (key("InvItem_PoisonGas"), "Poison gas"), (key("InvItem_BerserkDart"), "Berserk blades"),
    (key("InvItem_MortarBomb"), "Guillotine Gun shells"), (key("InvItem_Lockpicks"), "Lockpicks"), (key("InvItem_VoltaicBomb"), "Voltaic bombs"), (key("InvItem_Crafting_Chemical"), "Chemicals"), (key("InvItem_Crafting_Leather"), "Leather"),
    (key("InvItem_Crafting_Metal"), "Metal"), (key("InvItem_Crafting_Silk"), "Silk"), (0x27ce_7de3, "Medicine"), (0xaf38_cb43, "Throwing weapons"), (0x1caf_600c, "Fire barrels"), (0x2f16_14fd, "Air rifle darts 1"), (0xf665_9c86, "Air rifle darts 2"),
    // Lists of things, that no number counts.
    (key("InvItem_Weapon"), "Weapons"), (key("InvItem_Upgrades"), "Upgrades"), (key("InvItem_QuestItem"), "Collectibles and quest items"), (0x7bb4_b02e, "Goods"), (key("InvItem_Recipe"), "Recipes"), (key("InvItem_Outfit"), "Outfits"),
    (0x688f_64b0, "Outfits and looks"), (key("InvItem_Hat"), "Hats"), (key("InvItem_AvatarGear"), "Gear"), (key("InvItem_Crafting_Recipe"), "Crafting plans"), (key("InvItem_LondonUpgrades"), "Gang upgrades"), (key("InvItem_PistolHolster"), "Holsters"),
    (key("InvItem_WeaponUpgrade"), "Weapon upgrades"), (key("InvItem_ShopQuestItem"), "Shop quests"),
];
