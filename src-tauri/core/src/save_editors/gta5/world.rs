//! Los Santos: missions, Strangers and Freaks, collectibles, the 100% list,
//! businesses, flight school, director mode, heist crew, what the story opened.
use super::super::resident_evil_classics::tick_all;
use super::*;

const FLOW: u32 = 0x2FC0_B451;
const MISSIONS: u32 = 0x739B_7568;
const STRANGERS: u32 = 0xA2A5_2C6E;
const STRANGERS_DONE: u32 = 0x91D9_4BB8;
/// Where the game counts the missions it passed.
const PASSED: [u32; 2] = [0x83B9_CA30, 0xFAA5_7378];
/// The state of a stranger: every bit once it is done, two of them before.
const STRANGER_DONE: i32 = 63;
const STRANGER_NEW: i32 = 0b01_0010;
/// Damaged Goods: the game never sets its flag, only three bits of the state.
const DAMAGED_GOODS: usize = 36;

const LIST: u32 = 0x1A34_1F71;
/// Name (16 letters), weight, done, category of a line of the 100% list.
const LINE: [u32; 4] = [0x2D4B_9B3A, 0x8EF7_2701, 0x1178_2F19, 0xEB56_86E6];
const EVENTS: usize = 14;

const PROPERTIES: [u32; 2] = [0x3830_1D26, 0xD6B3_AB33];
/// Owner, state and date of a business.
const PROPERTY: [u32; 3] = [0xBE27_B286, 0xAD21_F043, 0x9EEC_B4A5];
const NOBODY: i64 = 145;
const BOUGHT: i64 = 5;
const BUSINESSES: [(&str, &str); 15] = [
    ("PROPERTY_TOWING_IMPOUND", "Towing Impound"), ("PROPERTY_TAXI_LOT", "Downtown Cab Co."), ("PROPERTY_ARMS_TRAFFICKING", "McKenzie Field Hangar"), ("PROPERTY_SONAR_COLLECTIONS", "Sonar Collections Dock"), ("PROPERTY_CAR_MOD_SHOP", "Car mod shop"),
    ("PROPERTY_CINEMA_VINEWOOD", "Cinema, Vinewood"), ("PROPERTY_CINEMA_DOWNTOWN", "Cinema, Downtown"), ("PROPERTY_CINEMA_MORNINGWOOD", "Cinema, Morningwood"), ("PROPERTY_GOLF_CLUB", "Los Santos Golf Club"), ("PROPERTY_CAR_SCRAP_YARD", "Car Scrapyard"),
    ("PROPERTY_WEED_SHOP", "Smoke on the Water"), ("PROPERTY_BAR_TEQUILALA", "Tequi-la-la"), ("PROPERTY_BAR_PITCHERS", "Pitchers"), ("PROPERTY_BAR_HEN_HOUSE", "The Hen House"), ("PROPERTY_BAR_HOOKIES", "Hookies"),
];
/// Who buys each one in the game: Trevor has the airfield, Michael the cinemas, Franklin the rest.
fn usual_owner(index: usize) -> usize { match index { 2 => 2, 5..=7 => 0, _ => 1 } }

const DIRECTOR: [(&str, &str, i32); 4] = [("BitsetCharacterStoryUnlock", "Story characters", 268_402_687), ("BitsetCharacterHeistUnlock", "Heist crew", 8191), ("BitsetCharacterSpecialUnlock", "Special characters", 268_402_687), ("BitsetCharacterAnimalUnlock", "Animals", 2_097_151)];

const CREW: u32 = 0xA338_2ECE;
/// Bits 1 to 13, one for each member.
const CREW_ALL: i32 = ((1 << 13) - 1) << 1;

const PILOTS: u32 = 0x93E8_FC1E;
const LESSONS: [&str; 12] = ["PSC_Takeoff", "PSC_Landing", "PSC_Inverted", "PSC_Knifing", "PSC_loopTheLoop", "PSC_FlyLow", "PSC_DaringLanding", "PSC_planeCourse", "PSC_heliCourse", "PSC_heliSpeedRun", "PSC_parachuteOntoTarget", "PSC_chuteOntoMovingTarg"];
const MEDALS: [&str; 4] = ["None", "Bronze", "Silver", "Gold"];

const CLOCK: u32 = 0x765F_B4E3;
const HOUR: u32 = 0xC889_3D05;
const MINUTE: u32 = 0xFB8C_5018;

const FLAGS: [&str; 6] = ["Unlocks", "Story", "Heists", "Collections finished", "Epsilon Program", "Messages"];

fn number(row: &Value, index: usize) -> usize { row[index].as_u64().unwrap_or(0) as usize }

// ── The 100% list ──

struct Line { index: usize, label: String, weight: f32, done: Node, category: i32 }

fn checklist(save: &Save) -> Vec<Line> {
    let Some(table) = save.pso.find(&save.script, LIST) else { return Vec::new() };
    save.pso.children(&table).into_iter().filter(Node::is_structure).enumerate().filter_map(|(index, line)| {
        let [label, weight, done, category] = LINE.map(|name| save.pso.child(&line, name));
        let (label, done, category) = (label?, done?, category?);
        let text: String = save.pso.data.get(label.at..label.at + 16)?.iter().take_while(|letter| **letter != 0).map(|letter| char::from(*letter)).collect();
        (!text.is_empty() && done.is_int()).then(|| Line { index, label: text, weight: weight.map_or(0.0, |weight| save.pso.float(&weight)), done, category: save.pso.int(&category) })
    }).collect()
}

/// The percentage and the numbers of the pause menu, worked out from the list as the game does.
fn count_again(save: &mut Save) -> Result<()> {
    let lines = checklist(save);
    if lines.is_empty() { return Ok(()) }
    let done = |category: i32| lines.iter().filter(|line| line.category == category && save.pso.int(&line.done) != 0).count();
    let total = |category: i32| lines.iter().filter(|line| line.category == category).count();
    let weight: f32 = lines.iter().filter(|line| matches!(line.category, 1 | 3 | 7 | 11 | 13) && save.pso.int(&line.done) != 0).map(|line| line.weight).sum();
    let events = done(9).min(EVENTS);
    let percent = (weight + 5.0 * events as f32 / EVENTS as f32).clamp(0.0, 100.0);
    let part = |done: usize, total: usize| (100 * done).checked_div(total).unwrap_or(0) as i64;
    let figures = [
        ("NUM_MISSIONS_COMPLETED", done(1) as i64), ("NUM_MINIGAMES_COMPLETED", done(3) as i64), ("NUM_RNDPEOPLE_COMPLETED", done(7) as i64), ("NUM_RNDEVENTS_COMPLETED", events as i64), ("NUM_MISC_COMPLETED", (done(11) + done(13)) as i64),
        ("PERCENT_STORY_MISSIONS", part(done(1), total(1))), ("PERCENT_ODDJOBS", part(done(3), total(3))), ("PERCENT_AMBIENT_MISSIONS", part(done(7) + events, total(7) + EVENTS)),
    ];
    if let Some(at) = save.decimal.place("TOTAL_PROGRESS_MADE") { save.pso.data.put_big(at, percent.to_bits())? }
    figures.iter().try_for_each(|(name, value)| save.set_stat(name, *value))
}

fn tick(save: &mut Save, fits: impl Fn(&Line) -> bool, done: bool) -> Result<()> {
    for line in checklist(save).iter().filter(|line| fits(line)) { save.pso.put(&line.done, done.into())? }
    Ok(())
}

/// The lines nothing else on this page changes, by group of the pause menu.
fn free_lines(save: &Save) -> Vec<(&'static str, Line)> {
    let taken: Vec<&str> = rows("story", "strangers").iter().map(|row| row[3].text()).chain(KINDS.iter().map(|kind| kind.line)).filter(|label| !label.is_empty()).collect();
    let missions: Vec<i64> = rows("story", "missions").iter().filter_map(|row| row[3].as_i64()).collect();
    checklist(save).into_iter().filter(|line| !taken.contains(&line.label.as_str()) && !missions.contains(&(line.index as i64)) && !line.label.starts_with("SC_MGPS")).filter_map(|line| {
        Some((match line.category { 1 => "Missions", 3 | 4 => "Hobbies and pastimes", 7 | 8 => "Strangers and Freaks", 9 => "Random events", 11..=14 => "Miscellaneous", _ => return None }, line))
    }).collect()
}

fn name_of(label: &str) -> String { data("story")["checklist"][label].as_str().unwrap_or(label).into() }

// ── Missions ──

/// The records of the story missions, or of the strangers: six values each.
fn records(save: &Save, path: &[u32]) -> Vec<Vec<Node>> {
    let all: Vec<Vec<Node>> = save.under(path).map(|list| save.pso.children(&list)).unwrap_or_default().iter().map(|record| save.pso.children(record)).collect();
    if all.iter().all(|record| record.len() == 6 && record[..5].iter().all(Node::is_int)) { all } else { Vec::new() }
}

fn missions(save: &Save) -> Vec<Vec<Node>> { records(save, &[FLOW, MISSIONS]) }
fn strangers(save: &Save) -> Vec<Vec<Node>> { records(save, &[STRANGERS]) }

fn mission_done(save: &Save, record: &[Node]) -> bool { save.pso.int(&record[0]) != 0 }
fn stranger_done(save: &Save, record: &[Node]) -> bool { save.pso.int(&record[1]) != 0 || save.pso.int(&record[0]) & 32 != 0 }

/// The game numbers what is done in a single order, missions and strangers together.
fn next_place(save: &Save) -> i64 {
    let story = missions(save).iter().filter(|record| mission_done(save, record)).map(|record| save.pso.int(&record[3])).max();
    let others = strangers(save).iter().filter(|record| stranger_done(save, record)).map(|record| save.pso.int(&record[3])).max();
    i64::from(story.into_iter().chain(others).max().unwrap_or(-1)) + 1
}

fn set_mission(save: &mut Save, row: &Value, done: bool) -> Result<()> {
    let all = missions(save);
    let Some(record) = all.get(number(row, 0)) else { bail!("This mission is not in this save.") };
    if mission_done(save, record) == done { return Ok(()) }
    let place = if done { next_place(save) } else { -1 };
    let counter = save.under(&PASSED).filter(Node::is_int);
    let count = counter.map_or(0, |counter| i64::from(save.pso.int(&counter)));
    let now = if done { count + 1 } else { (count - 1).max(0) };
    save.pso.put(&record[0], done.into())?;
    save.pso.put(&record[3], place)?;
    if !done { save.pso.put(&record[4], 0)?; save.pso.put(&record[5], 0)? }
    if let Some(counter) = counter { save.pso.put(&counter, now)? }
    // The Jewel Store Job has a statistic for each approach.
    let loud = rows("story", "missions").iter().any(|row| row[5] == "JewelStore" && row[6] == "B" && all.get(number(row, 0)).is_some_and(|record| mission_done(save, record)));
    save.set_stat(&row[4].text().replace('*', if loud { "B" } else { "A" }), if done { now } else { 0 })?;
    // Two approaches share a line: it stays while one of them is done.
    let Some(line) = row[3].as_i64().filter(|line| *line >= 0) else { return Ok(()) };
    let kept = done || rows("story", "missions").iter().any(|other| other[3] == line && all.get(number(other, 0)).is_some_and(|record| mission_done(save, record)));
    tick(save, |one| one.index as i64 == line, kept)
}

fn set_stranger(save: &mut Save, row: &Value, done: bool) -> Result<()> {
    let (all, index) = (strangers(save), number(row, 0));
    let Some(record) = all.get(index) else { bail!("This mission is not in this save.") };
    if stranger_done(save, record) == done { return Ok(()) }
    let (place, state, quiet) = (if done { next_place(save) } else { -1 }, save.pso.int(&record[0]), index == DAMAGED_GOODS);
    save.pso.put(&record[0], i64::from(if done { state | if quiet { 56 } else { STRANGER_DONE } } else { state & STRANGER_NEW }))?;
    save.pso.put(&record[1], i64::from(done && !quiet))?;
    save.pso.put(&record[3], place)?;
    if !done { save.pso.put(&record[5], 0)? }
    if let Some(counter) = save.pso.child(&save.script, STRANGERS_DONE).filter(Node::is_int) { let now = i64::from(save.pso.int(&counter)) + if done { 1 } else { -1 }; save.pso.put(&counter, now.max(0))? }
    let label = row[3].text();
    if label.is_empty() { Ok(()) } else { tick(save, |line| line.label == label, done) }
}

/// "The Bureau Raid", for the missions that belong to a choice of the story.
fn chapter(choice: &str) -> &'static str {
    match choice { "JewelStore" => "the Jewel Store Job", "Merryweather" => "the Merryweather Heist", "BureauRaid" => "the Bureau Raid", "BigScore" => "the Big Score", _ => "the ending" }
}

// ── Collectibles ──

/// Where the found ones are kept: bits of the long statistics from a number, or bits of fields of the script.
enum Found { Packed(usize), Fields(&'static [&'static [&'static str]]), Bridges, Peyote, Jumps, Count(&'static [&'static str]) }

struct Kind { id: &'static str, name: &'static str, found: Found, bits: fn() -> Vec<usize>, stat: &'static str, line: &'static str, needed: usize }

/// The bits of the bridges: these are the knife flights, and five are not used.
const KNIVES: [usize; 15] = [33, 34, 35, 36, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60];
const NO_BRIDGE: [usize; 5] = [2, 8, 37, 65, 66];
const FIRST_BRIDGES: u32 = 0xF144_B45F;
const JUMPS: u32 = 0x6EC0_87BF;
/// The first long statistic of the found things, and how many bits each one has.
const PACK: (usize, usize) = (705, 64);
const STUNTS: usize = 50;

const KINDS: [Kind; 12] = [
    Kind { id: "letters", name: "Letter scraps", found: Found::Packed(705), bits: || (0..50).collect(), stat: "NUM_HIDDEN_PACKAGES_0", line: "SC_CO_DLS1", needed: 50 },
    Kind { id: "spaceship", name: "Spaceship parts", found: Found::Packed(755), bits: || (0..50).collect(), stat: "NUM_HIDDEN_PACKAGES_1", line: "SC_CO_UFOP1", needed: 50 },
    Kind { id: "epsilon", name: "Epsilon tracts", found: Found::Packed(805), bits: || (0..10).collect(), stat: "NUM_HIDDEN_PACKAGES_2", line: "", needed: 0 },
    Kind { id: "waste", name: "Nuclear waste", found: Found::Packed(815), bits: || (0..30).collect(), stat: "NUM_HIDDEN_PACKAGES_3", line: "SC_MSC_SON", needed: 30 },
    Kind { id: "submarine", name: "Submarine pieces", found: Found::Packed(845), bits: || (0..30).collect(), stat: "NUM_HIDDEN_PACKAGES_4", line: "SC_MSC_DIV", needed: 30 },
    Kind { id: "peyote", name: "Peyote plants", found: Found::Peyote, bits: || (0..15).chain(32..38).chain(64..70).collect(), stat: "NUM_HIDDEN_PACKAGES_5", line: "", needed: 0 },
    Kind { id: "mosaics", name: "Monkey mosaics", found: Found::Fields(&[&["PHOTOGRAPHY_MONKEY_FLAGS", "PHOTOGRAPHY_MONKEY_FLAGS_1"], &["PHOTOGRAPHY_MONKEY_FLAGS", "PHOTOGRAPHY_MONKEY_FLAGS_2"]]), bits: || (0..50).collect(), stat: "NUM_HIDDEN_PACKAGES_6", line: "", needed: 0 },
    Kind { id: "bridges", name: "Under the Bridge", found: Found::Bridges, bits: || (0..70).filter(|bit| !KNIVES.contains(bit) && !NO_BRIDGE.contains(bit)).collect(), stat: "SP_UNDER_THE_BRIDGE_COUNT", line: "SC_MSC_BRG", needed: 25 },
    Kind { id: "knives", name: "Knife flights", found: Found::Bridges, bits: || KNIVES.to_vec(), stat: "SP_KNIFE_FLIGHTS_COUNT", line: "SC_MSC_KFT", needed: 8 },
    Kind { id: "signs", name: "For sale signs", found: Found::Fields(&[&["FOR_SALE_SIGN_DESTROYED_FLAGS"]]), bits: || (0..15).collect(), stat: "", line: "", needed: 0 },
    Kind { id: "parachute", name: "Parachute jumps", found: Found::Jumps, bits: || (0..13).collect(), stat: "", line: "SC_MG_BJUM", needed: 13 },
    Kind { id: "stunts", name: "Stunt jumps", found: Found::Count(&["STUNT_JUMPS_SAVED_STRUCT", "STUNT_JUMPS_iStuntJumpsCompleted"]), bits: || (0..STUNTS).collect(), stat: "", line: "SC_MSC_STJ", needed: 25 },
];

impl Kind {
    /// The numbers of the script that hold the bits, 32 each.
    fn fields(&self, save: &Save) -> Option<Vec<Node>> {
        let nodes: Vec<Node> = match self.found {
            Found::Packed(_) => return Some(Vec::new()),
            Found::Fields(all) => all.iter().map(|path| save.named(path)).collect::<Option<_>>()?,
            Found::Bridges => vec![save.under(&[FIRST_BRIDGES])?, save.named(&["BRIDGES_FLOWN_UNDER_FLAGS_2"])?, save.named(&["BRIDGES_FLOWN_UNDER_FLAGS_3"])?],
            Found::Peyote => save.pso.children(&save.named(&["PEYOTE_PICKUP_OF_TYPE_FOUND"])?).into_iter().take(3).collect(),
            Found::Jumps => vec![save.pso.child(&save.named(&["BASEJUMP_SAVED_STRUCT"])?, JUMPS)?],
            Found::Count(path) => vec![save.named(path)?],
        };
        nodes.iter().all(Node::is_int).then_some(nodes).filter(|nodes| self.count_only() || (self.bits)().iter().all(|bit| bit / 32 < nodes.len()))
    }

    fn count_only(&self) -> bool { matches!(self.found, Found::Count(_)) }

    /// (the found ones, all of them); nothing when this save does not hold this kind.
    fn progress(&self, save: &Save) -> Option<(usize, usize)> {
        let (fields, bits) = (self.fields(save)?, (self.bits)());
        let found = match self.found {
            Found::Packed(first) => {
                let mut found = 0;
                for bit in &bits {
                    let at = first + bit - PACK.0;
                    found += (save.long(&format!("SP_PSTAT_BOOL{}", at / PACK.1))? >> (at % PACK.1) & 1) as usize;
                }
                found
            }
            Found::Count(_) => (save.pso.int(&fields[0]).max(0) as usize).min(bits.len()),
            _ => bits.iter().filter(|bit| save.pso.int(&fields[**bit / 32]) >> (**bit % 32) & 1 == 1).count(),
        };
        Some((found, bits.len()))
    }

    fn set(&self, save: &mut Save, on: bool) -> Result<()> {
        let Some(fields) = self.fields(save) else { return Ok(()) };
        let bits = (self.bits)();
        match self.found {
            Found::Packed(first) => for bit in &bits {
                let at = first + bit - PACK.0;
                let name = format!("SP_PSTAT_BOOL{}", at / PACK.1);
                let (now, mask) = (save.long(&name).unwrap_or(0), 1u64 << (at % PACK.1));
                save.set_long(&name, if on { now | mask } else { now & !mask })?;
            },
            Found::Count(_) => save.pso.put(&fields[0], if on { bits.len() as i64 } else { 0 })?,
            _ => for bit in &bits {
                let (field, mask) = (&fields[bit / 32], 1i32 << (bit % 32));
                let now = save.pso.int(field);
                save.pso.put(field, i64::from(if on { now | mask } else { now & !mask }))?;
            },
        }
        let count = if on { bits.len() } else { 0 };
        if !self.stat.is_empty() { save.set_stat(self.stat, count as i64)? }
        if self.line.is_empty() { Ok(()) } else { tick(save, |line| line.label == self.line, count >= self.needed) }
    }
}

// ── The other things of the story ──

fn business(save: &Save, name: &str) -> Option<[Node; 3]> {
    let entry = save.pso.child(&save.under(&PROPERTIES)?, joaat(name))?;
    let [owner, state, date] = PROPERTY.map(|name| save.pso.child(&entry, name).filter(Node::is_int));
    Some([owner?, state?, date?])
}

fn director(save: &Save, name: &str) -> Option<Node> { save.named(&["DIRECTOR_SAVED_STRUCT", name]).filter(Node::is_int) }

fn crew(save: &Save, name: &str) -> Option<Node> { save.pso.child(&save.under(&[CREW])?, joaat(name)).filter(Node::is_int) }

/// The medal of a lesson of Franklin, and whether it is passed.
fn lesson(save: &Save, name: &str) -> Option<(Node, Node)> {
    let lesson = save.pso.path(&save.under(&[PILOTS])?, &[joaat("structPilotSchool_p1"), joaat(name)])?;
    Some((save.pso.child(&lesson, joaat("eMedal")).filter(Node::is_int)?, save.pso.child(&lesson, joaat("HasPassedLesson")).filter(Node::is_int)?))
}

fn lesson_name(index: usize) -> String { name_of(&format!("SC_MGPS{}", index + 1)).replace("Flight School: ", "").replace(" (win a medal)", "") }

fn flags(save: &Save) -> Vec<(&'static Value, Node)> {
    let Some(list) = save.named(&["FLOW_STRUCT", "MF_CONTROLS_STRUCT", "MF_CONTROL_FLAGIDS"]) else { return Vec::new() };
    let nodes = save.pso.children(&list);
    rows("story", "flags").iter().filter_map(|row| Some((row, *nodes.iter().find(|node| node.name == joaat(row[0].text()) && node.is_int())?))).collect()
}

fn clock(save: &Save, name: u32) -> Option<Node> { save.pso.path(&save.pso.root(), &[CLOCK, name]).filter(Node::is_int) }

// ── The page ──

pub fn sheet(save: &Save, file: &str, place: &str) -> Value {
    let mut fields = Vec::new();
    for (key, label, name, high) in [("Hour", "Hour", HOUR, 23), ("Minute", "Minute", MINUTE, 59)] { if let Some(at) = clock(save, name) { fields.push(labeled(field(key, i64::from(save.pso.int(&at)).clamp(0, high), "Clock of the game", 0, high), label)) } }
    let mut panels = Vec::new();
    let story = missions(save);
    let entries: Vec<Value> = rows("story", "missions").iter().filter_map(|row| {
        let done = mission_done(save, story.get(number(row, 0))?);
        let entry = toggle(row[0].string(), row[2].text(), done);
        Some(if row[5].text().is_empty() { entry } else { noted(entry, &format!("Only one way for {}.", chapter(row[5].text()))) })
    }).collect();
    if !entries.is_empty() { panels.push(panel("missions", "Missions", entries, "In the order of the story. The game skips a mission that is already done: tick them from the first one, with a copy of your save kept aside.")) }
    let people = strangers(save);
    let entries: Vec<Value> = rows("story", "strangers").iter().filter_map(|row| Some(noted(toggle(row[0].string(), row[2].text(), stranger_done(save, people.get(number(row, 0))?)), row[1].text()))).collect();
    if !entries.is_empty() { panels.push(panel("strangers", "Strangers and Freaks", entries, "")) }
    let entries: Vec<Value> = KINDS.iter().filter_map(|kind| { let (found, all) = kind.progress(save)?; Some(noted(toggle(kind.id, kind.name, found >= all), &format!("{found} of {all} found."))) }).collect();
    if !entries.is_empty() { panels.push(panel("collectibles", "Collectibles", entries, "Off puts every one back on the map.")) }
    let entries: Vec<Value> = free_lines(save).into_iter().map(|(group, line)| noted(toggle(line.index, &name_of(&line.label), save.pso.int(&line.done) != 0), group)).collect();
    if !entries.is_empty() { panels.push(panel("list", "The rest of the 100%", entries, "The missions, the strangers, the collectibles and the flight school have their own page: their lines follow.")) }
    let entries: Vec<Value> = LESSONS.iter().enumerate().filter_map(|(index, name)| Some(choice(index, &lesson_name(index), Some(save.pso.int(&lesson(save, name)?.0).clamp(0, 3) as usize), &MEDALS))).collect();
    if !entries.is_empty() { panels.push(panel("flight", "Flight School", entries, "The medals of Franklin.")) }
    let owners: Vec<&str> = std::iter::once("Nobody").chain(WHO).collect();
    let entries: Vec<Value> = BUSINESSES.iter().enumerate().filter_map(|(index, (name, label))| {
        let owner = save.pso.int(&business(save, name)?[0]);
        Some(choice(index, label, Some(usize::try_from(owner).ok().filter(|owner| *owner < WHO.len()).map_or(0, |owner| owner + 1)), &owners))
    }).collect();
    if !entries.is_empty() { panels.push(panel("businesses", "Businesses", entries, "The owner gets the money every week. Some only take one of the three in the game.")) }
    let entries: Vec<Value> = DIRECTOR.iter().enumerate().filter_map(|(index, (name, label, all))| {
        let now = save.pso.int(&director(save, name)?) & all;
        Some(noted(toggle(index, label, now == *all), &format!("{} of {} actors.", now.count_ones(), all.count_ones())))
    }).collect();
    if !entries.is_empty() { panels.push(panel("director", "Director Mode", entries, "The actors you can play in Director Mode, animals included.")) }
    let mut entries = Vec::new();
    if let Some(at) = crew(save, "Crew_Unlocked_Bitset") { let now = save.pso.int(&at) & CREW_ALL; entries.push(noted(toggle("unlocked", "Everyone can be hired", now == CREW_ALL), &format!("{} of 13.", now.count_ones()))) }
    if let Some(at) = crew(save, "Crew_Dead_Bitset") { let now = save.pso.int(&at) & CREW_ALL; entries.push(noted(toggle("alive", "Everyone is alive", now == 0), &format!("{} died in a heist.", now.count_ones()))) }
    if !entries.is_empty() { panels.push(panel("crew", "Heist crew", entries, "")) }
    let known = flags(save);
    for (index, group) in FLAGS.iter().enumerate() {
        let entries: Vec<Value> = known.iter().filter(|(row, _)| row[1] == *group).map(|(row, node)| toggle(row[0].text(), row[2].text(), save.pso.int(node) != 0)).collect();
        if !entries.is_empty() { panels.push(panel(&format!("flags{index}"), if index == 0 { "Opened by the story" } else { group }, entries, "What the game notes as the story goes: change one only if you know what it does.")) }
    }
    panels.push(panel("file", "File", vec![noted(toggle("sealed", "Encrypted for the console", save.sealed), "The game only reads an encrypted save. Untick it to open the file with another tool.")], ""));
    let mut presets = Vec::new();
    if !save.sealed { presets.push(preset("sealed", "Encrypt it for the console", "gem", "This save was opened by another tool: the game cannot read it as it is.", json!({ "panels": { "file": { "sealed": 1 } } }))) }
    presets.extend(tick_all("collectibles", "Every collectible", "map", "Letters, spaceship parts, waste, submarine, peyote, mosaics, bridges, jumps.", &panels, &["collectibles"]));
    presets.extend(tick_all("strangers", "Every Stranger and Freak", "book", "The 63 missions of the strangers.", &panels, &["strangers"]));
    presets.extend(tick_all("director", "Every actor of Director Mode", "star", "Story, heists, special ones and animals.", &panels, &["director"]));
    presets.extend(tick_all("crew", "The whole heist crew", "heart", "Everyone can be hired, and nobody is dead.", &panels, &["crew"]));
    let gold: Map<String, Value> = LESSONS.iter().enumerate().filter(|(_, name)| lesson(save, name).is_some_and(|(medal, _)| save.pso.int(&medal) != 3)).map(|(index, _)| (index.to_string(), 3.into())).collect();
    if !gold.is_empty() { presets.push(preset("flight", "Gold at the Flight School", "trophy", "The twelve lessons.", json!({ "panels": { "flight": gold } }))) }
    let free: Map<String, Value> = BUSINESSES.iter().enumerate().filter(|(_, (name, _))| business(save, name).is_some_and(|[owner, ..]| !(0..3).contains(&save.pso.int(&owner)))).map(|(index, _)| (index.to_string(), (usual_owner(index) + 1).into())).collect();
    if !free.is_empty() { presets.push(preset("businesses", "Every business", "soul", "Given to the one who can buy it in the game.", json!({ "panels": { "businesses": free } }))) }
    presets.extend(tick_all("complete", "The rest of the 100%", "trophy", "Hobbies, random events and the other lines of the list.", &panels, &["list"]));
    let percent = save.decimal.place("TOTAL_PROGRESS_MADE").and_then(|at| save.pso.data.big(at).ok()).map_or(0.0, f32::from_bits);
    json!({ "id": "world", "file": file, "name": "Los Santos", "place": "The story", "tabName": "Save", "panelsName": "Story and city", "slot": 4, "fields": fields, "inventory": [], "canAdd": [], "separateCopies": [], "panels": panels, "places": [], "groups": [], "presets": presets, "warnings": [],
        "about": [["Save", place], ["Name", save.title()], ["Progress", format!("{percent:.1}%")]] })
}

pub fn apply(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes, "fields") {
        let (name, high) = match key { "Hour" => (HOUR, 23), "Minute" => (MINUTE, 59), _ => bail!("Unknown value {key}.") };
        let value = clamp(value, 0, high, key)?;
        if let Some(at) = clock(save, name) { save.pso.put(&at, value)?; done.push(format!("{key} = {value}")) }
    }
    let panels = changes.key("panels");
    let named = |table: &str, name: &str, value: &Value| format!("{name}: {}", match (table, on(value)) { ("flags", true) => "on", ("flags", false) => "off", (_, true) => "done", _ => "to do" });
    // In the order of the story: the game numbers them as they are done.
    for (id, table, set) in [("missions", "missions", set_mission as fn(&mut Save, &Value, bool) -> Result<()>), ("strangers", "strangers", set_stranger)] {
        let asked = panels.key(id);
        for row in rows("story", table) {
            let value = asked.key(&row[0].string());
            if value.is_null() { continue }
            set(save, row, on(value))?;
            done.push(named(table, row[2].text(), value));
        }
    }
    for (key, value) in each(panels, "collectibles") {
        let kind = KINDS.iter().find(|kind| kind.id == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
        kind.set(save, on(value))?;
        done.push(named("", kind.name, value));
    }
    for (key, value) in each(panels, "list") {
        let Some(label) = free_lines(save).into_iter().find(|(_, line)| line.index.to_string() == key).map(|(_, line)| line.label) else { bail!("Unknown value {key}.") };
        tick(save, |line| line.label == label, on(value))?;
        done.push(named("", &name_of(&label), value));
    }
    for (key, value) in each(panels, "flight") {
        let index = key.parse::<usize>().ok().filter(|index| *index < LESSONS.len()).ok_or_else(|| Error::new("Unknown lesson."))?;
        let medal = clamp(value, 0, 3, "Medal")?;
        let Some((place, passed)) = lesson(save, LESSONS[index]) else { continue };
        save.pso.put(&place, medal)?;
        save.pso.put(&passed, i64::from(medal > 0))?;
        let label = format!("SC_MGPS{}", index + 1);
        tick(save, |line| line.label == label, medal > 0)?;
        done.push(format!("{}: {}", lesson_name(index), MEDALS[medal as usize].to_lowercase()));
    }
    for (key, value) in each(panels, "businesses") {
        let (name, label) = key.parse::<usize>().ok().and_then(|index| BUSINESSES.get(index)).ok_or_else(|| Error::new("Unknown business."))?;
        let owner = clamp(value, 0, 3, label)?;
        let Some([place, state, date]) = business(save, name) else { continue };
        let now = save.under(&[PROPERTIES[0], PROPERTY[2]]).map_or(0, |now| i64::from(save.pso.int(&now)));
        let kept = i64::from(save.pso.int(&state));
        save.pso.put(&place, if owner == 0 { NOBODY } else { owner - 1 })?;
        save.pso.put(&state, if owner == 0 { 0 } else if kept != 0 { kept } else { BOUGHT })?;
        save.pso.put(&date, if owner == 0 { 0 } else { now })?;
        done.push(format!("{label}: {}", if owner == 0 { "nobody" } else { WHO[owner as usize - 1] }));
    }
    for (key, value) in each(panels, "director") {
        let (name, label, all) = key.parse::<usize>().ok().and_then(|index| DIRECTOR.get(index)).ok_or_else(|| Error::new("Unknown actors."))?;
        if let Some(place) = director(save, name) { let now = save.pso.int(&place); save.pso.put(&place, i64::from(if on(value) { now | all } else { now & !all }))?; done.push(format!("Director Mode, {}: {}", label.to_lowercase(), if on(value) { "all" } else { "none" })) }
    }
    if on(panels.key("crew").key("unlocked")) { if let Some(place) = crew(save, "Crew_Unlocked_Bitset") { let now = save.pso.int(&place); save.pso.put(&place, i64::from(now | CREW_ALL))?; done.push("The whole heist crew can be hired".into()) } }
    if on(panels.key("crew").key("alive")) { if let Some(place) = crew(save, "Crew_Dead_Bitset") { let now = save.pso.int(&place); save.pso.put(&place, i64::from(now & !CREW_ALL))?; done.push("The whole heist crew is alive".into()) } }
    let known = flags(save);
    for index in 0..FLAGS.len() {
        for (key, value) in each(panels, &format!("flags{index}")) {
            let (row, place) = known.iter().find(|(row, _)| row[0] == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
            save.pso.put(place, on(value).into())?;
            done.push(named("flags", row[2].text(), value));
        }
    }
    if ["missions", "strangers", "collectibles", "list", "flight"].iter().any(|id| !panels.key(id).is_null()) { count_again(save)? }
    let sealed = panels.key("file").key("sealed");
    if !sealed.is_null() { save.sealed = on(sealed); done.push(if save.sealed { "Encrypted for the console" } else { "Left open for another tool" }.into()) }
    Ok(())
}
