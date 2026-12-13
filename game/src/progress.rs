//! 百日局按同一随机种子和实际下达的指令复原。每个推进成功的时辰单独记入。

pub const KEY: &str = "bairiyu.campaign.v1";
const LEGACY: &str = "bairiyu-run-1";
const HISTORICAL: &str = "bairiyu-run-2";
const PROGRESSIVE: &str = "bairiyu-run-3";
const FIELD_FIRST: &str = "bairiyu-run-4";
const FIRST_BALANCE: &str = "bairiyu-run-5";
const FIRST_LIVELIHOOD: &str = "bairiyu-run-6";
const MIDSEASON: &str = "bairiyu-run-7";
const CLINIC_PRESSURE: &str = "bairiyu-run-8";
const CIVIC_PRESSURE: &str = "bairiyu-run-9";
const RIVER_RELIEF: &str = "bairiyu-run-10";
const LIVELIHOOD_BALANCE: &str = "bairiyu-run-11";
const LABOR_PETITIONS: &str = "bairiyu-run-12";
const SEPARATE_COUNTY_AID: &str = "bairiyu-run-13";
const SCENARIO_PORRIDGE: &str = "bairiyu-run-14";
const VERSION: &str = "bairiyu-run-15";

pub enum Entry {
    Hour,
    Action { name: String, id: String, index: usize },
}

pub struct Journal {
    pub seed: u32,
    pub day: u32,
    pub time: u32,
    pub signature: u64,
    pub historical_neighbors: bool,
    pub progressive_desk: bool,
    pub field_first: bool,
    pub revised_balance: bool,
    pub livelihood_watch: bool,
    pub midseason_relief: bool,
    pub clinic_pressure: bool,
    pub civic_pressure: bool,
    pub river_relief_balance: bool,
    pub livelihood_balance: bool,
    pub labor_petitions: bool,
    pub separate_county_aid: bool,
    pub scenario_porridge: bool,
    pub precise_story_records: bool,
    pub entries: Vec<Entry>,
}

impl Journal {
    pub fn new(seed: u32) -> Self {
        Self { seed, day: 1, time: 0, signature: 0, historical_neighbors: true, progressive_desk: true, field_first: true, revised_balance: true, livelihood_watch: true, midseason_relief: true, clinic_pressure: true, civic_pressure: true, river_relief_balance: true, livelihood_balance: true, labor_petitions: true, separate_county_aid: true, scenario_porridge: true, precise_story_records: true, entries: Vec::new() }
    }

    pub fn encode(&self) -> String {
        use std::fmt::Write;
        let version = if self.labor_petitions && self.separate_county_aid {
                if self.precise_story_records && self.scenario_porridge { VERSION }
                else if self.scenario_porridge { SCENARIO_PORRIDGE } else { SEPARATE_COUNTY_AID }
            }
            else if self.labor_petitions { LABOR_PETITIONS }
            else if self.livelihood_balance { LIVELIHOOD_BALANCE }
            else if self.river_relief_balance { RIVER_RELIEF }
            else if self.civic_pressure { CIVIC_PRESSURE }
            else if self.clinic_pressure { CLINIC_PRESSURE }
            else if self.midseason_relief { MIDSEASON }
            else if self.livelihood_watch { FIRST_LIVELIHOOD }
            else if self.revised_balance { FIRST_BALANCE }
            else if self.field_first { FIELD_FIRST }
            else if self.progressive_desk { PROGRESSIVE }
            else if self.historical_neighbors { HISTORICAL } else { LEGACY };
        let mut save = format!("{version}\t{}\t{}\t{}\t{}\n", self.seed, self.day, self.time, self.signature);
        for entry in &self.entries {
            match entry {
                Entry::Hour => save.push_str("h\n"),
                Entry::Action { name, id, index } => { let _ = writeln!(save, "{name}\t{id}\t{index}"); }
            }
        }
        save
    }

    pub fn decode(save: &str) -> Option<Self> {
        if save.len() > 1_000_000 { return None; }
        let mut lines = save.lines();
        let mut header = lines.next()?.split('\t');
        let version = header.next()?;
        let (historical_neighbors, progressive_desk, field_first, revised_balance, livelihood_watch, midseason_relief, clinic_pressure) = match version {
            VERSION | SCENARIO_PORRIDGE | SEPARATE_COUNTY_AID | LABOR_PETITIONS | LIVELIHOOD_BALANCE | RIVER_RELIEF | CIVIC_PRESSURE | CLINIC_PRESSURE => (true, true, true, true, true, true, true),
            MIDSEASON => (true, true, true, true, true, true, false),
            FIRST_LIVELIHOOD => (true, true, true, true, true, false, false),
            FIRST_BALANCE => (true, true, true, true, false, false, false),
            FIELD_FIRST => (true, true, true, false, false, false, false),
            PROGRESSIVE => (true, true, false, false, false, false, false),
            HISTORICAL => (true, false, false, false, false, false, false),
            LEGACY => (false, false, false, false, false, false, false),
            _ => return None,
        };
        let seed = header.next()?.parse().ok()?;
        let day = header.next()?.parse().ok()?;
        let time = header.next()?.parse().ok()?;
        let signature = header.next()?.parse().ok()?;
        let start = crate::watch::START_HOUR;
        if header.next().is_some() || !(start..=crate::game::DAYS * 24).contains(&time)
            || !(1..=crate::game::DAYS).contains(&day) { return None; }
        let labor_petitions = matches!(version, VERSION | SCENARIO_PORRIDGE | SEPARATE_COUNTY_AID | LABOR_PETITIONS);
        let mut entries = Vec::new();
        let mut elapsed = start;
        for line in lines {
            if line == "h" {
                elapsed += 1;
                entries.push(Entry::Hour);
            } else {
                let mut fields = line.split('\t');
                let name = fields.next()?;
                let id = fields.next()?;
                let index = fields.next()?.parse().ok()?;
                if !recordable(name) || !valid_input(name, id, index) || fields.next().is_some()
                    || (name == "desk-unfold" && !progressive_desk)
                    || (matches!(name, "strategy-open" | "strategy-close") && !field_first)
                    || (name == "labor-reply" && !labor_petitions) { return None; }
                entries.push(Entry::Action { name: name.into(), id: id.into(), index });
            }
        }
        (elapsed == time).then_some(Self { seed, day, time, signature, historical_neighbors, progressive_desk, field_first, revised_balance, livelihood_watch, midseason_relief, clinic_pressure, civic_pressure: matches!(version, VERSION | SCENARIO_PORRIDGE | SEPARATE_COUNTY_AID | LABOR_PETITIONS | LIVELIHOOD_BALANCE | RIVER_RELIEF | CIVIC_PRESSURE), river_relief_balance: matches!(version, VERSION | SCENARIO_PORRIDGE | SEPARATE_COUNTY_AID | LABOR_PETITIONS | LIVELIHOOD_BALANCE | RIVER_RELIEF), livelihood_balance: matches!(version, VERSION | SCENARIO_PORRIDGE | SEPARATE_COUNTY_AID | LABOR_PETITIONS | LIVELIHOOD_BALANCE), labor_petitions, separate_county_aid: matches!(version, VERSION | SCENARIO_PORRIDGE | SEPARATE_COUNTY_AID), scenario_porridge: matches!(version, VERSION | SCENARIO_PORRIDGE), precise_story_records: version == VERSION, entries })
    }
}

pub fn recordable(action: &str) -> bool {
    matches!(action, "personal" | "arrival-skip" | "desk-unfold" | "strategy-open" | "strategy-close" | "field-check" | "field-plan" | "field-guide" | "accounts-read"
        | "county-open" | "county-inspect" | "county-choose"
        | "county-book" | "folio-latest" | "gate-folio" | "county-archive" | "county-close"
        | "gate-prep" | "gate-place" | "gate-end" | "mouth-work" | "scene" | "order-draft" | "guide-order" | "guide-personal"
        | "field-dike" | "council" | "neighbors" | "nb-init" | "nb-full" | "nb-half" | "nb-argue" | "nb-admit"
        | "nb-refuse" | "nb-close" | "lead-go" | "council-close" | "accord-sign" | "favor"
        | "labor-reply" | "order-stamp" | "order-cancel" | "opt" | "dlgnext" | "dlgskip" | "tutopen" | "tutnext" | "tutdone")
}

fn valid_input(name: &str, id: &str, index: usize) -> bool {
    if id.len() > 80 || index > 100 { return false; }
    match name {
        "scene" | "guide-order" | "guide-personal" | "gate-place" | "nb-init" | "nb-full" | "nb-half" | "nb-argue" | "nb-admit" | "nb-refuse" => index < 3,
        "field-dike" => index < 4,
        "council" => index < 5,
        "labor-reply" => id.is_empty() && index < 2,
        "desk-unfold" => index == 0 && matches!(id, "river" | "supplies" | "market" | "neighbors" | "full"),
        "strategy-open" | "strategy-close" => id.is_empty() && index == 0,
        _ => true,
    }
}

pub fn signature(state: &str) -> u64 {
    state.bytes().fold(0xcbf29ce484222325u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labor_reply_has_a_new_rules_version_and_a_replay_entry() {
        let mut journal = Journal::new(1841);
        journal.time = crate::watch::START_HOUR;
        journal.entries.push(Entry::Action { name: "labor-reply".into(), id: String::new(), index: 0 });
        let raw = journal.encode();
        assert!(Journal::decode(&raw).unwrap().separate_county_aid);
        let v12 = raw.replacen(VERSION, LABOR_PETITIONS, 1);
        let prior = Journal::decode(&v12).unwrap();
        assert!(prior.labor_petitions && !prior.separate_county_aid);
        assert_eq!(prior.encode(), v12);
        assert!(Journal::decode(&raw.replacen(VERSION, LIVELIHOOD_BALANCE, 1)).is_none());
        journal.entries.clear();
        journal.labor_petitions = false;
        let old = Journal::decode(&journal.encode()).unwrap();
        assert!(old.livelihood_balance && !old.labor_petitions);
    }

    #[test]
    fn writes_and_validates_the_version_and_timeline() {
        let mut journal = Journal::new(1841);
        journal.time = 7;
        journal.signature = 845;
        journal.entries.push(Entry::Action { name: "opt".into(), id: String::new(), index: 1 });
        journal.entries.push(Entry::Hour);
        let raw = journal.encode();
        let current = Journal::decode(&raw).unwrap();
        assert!(current.scenario_porridge && current.precise_story_records);
        let v14 = raw.replacen(VERSION, SCENARIO_PORRIDGE, 1);
        let previous = Journal::decode(&v14).unwrap();
        assert!(previous.scenario_porridge && !previous.precise_story_records);
        assert_eq!(previous.encode(), v14);
        let v13 = raw.replacen(VERSION, SEPARATE_COUNTY_AID, 1);
        let old_kitchens = Journal::decode(&v13).unwrap();
        assert!(old_kitchens.separate_county_aid && !old_kitchens.scenario_porridge);
        assert_eq!(old_kitchens.encode(), v13);
        assert!(current.progressive_desk && current.field_first);
        assert!(current.livelihood_watch);
        assert!(current.midseason_relief);
        assert!(current.clinic_pressure && current.civic_pressure && current.river_relief_balance && current.livelihood_balance);
        let v10 = raw.replace(VERSION, RIVER_RELIEF);
        let loaded = Journal::decode(&v10).unwrap();
        assert!(loaded.civic_pressure && loaded.river_relief_balance && !loaded.livelihood_balance);
        assert_eq!(loaded.encode(), v10);
        let v9 = raw.replace(VERSION, CIVIC_PRESSURE);
        let loaded = Journal::decode(&v9).unwrap();
        assert!(loaded.civic_pressure && !loaded.river_relief_balance);
        assert_eq!(loaded.encode(), v9);
        let previous = raw.replace(VERSION, CLINIC_PRESSURE);
        let loaded = Journal::decode(&previous).unwrap();
        assert!(loaded.clinic_pressure && !loaded.civic_pressure);
        assert_eq!(loaded.encode(), previous);
        assert_eq!(current.encode(), raw);
        let midseason = raw.replace(VERSION, MIDSEASON);
        let loaded = Journal::decode(&midseason).unwrap();
        assert!(loaded.midseason_relief && !loaded.clinic_pressure);
        assert_eq!(loaded.encode(), midseason);
        let first_livelihood = raw.replace(VERSION, FIRST_LIVELIHOOD);
        let loaded = Journal::decode(&first_livelihood).unwrap();
        assert!(loaded.livelihood_watch && !loaded.midseason_relief);
        assert_eq!(loaded.encode(), first_livelihood);
        let first_balance = raw.replace(VERSION, FIRST_BALANCE);
        let loaded = Journal::decode(&first_balance).unwrap();
        assert!(loaded.revised_balance && !loaded.livelihood_watch);
        assert_eq!(loaded.encode(), first_balance);
        let progressive = raw.replace(VERSION, PROGRESSIVE);
        let loaded = Journal::decode(&progressive).unwrap();
        assert!(loaded.progressive_desk && !loaded.field_first);
        assert_eq!(loaded.encode(), progressive);
        let historical = raw.replace(VERSION, HISTORICAL);
        let loaded = Journal::decode(&historical).unwrap();
        assert!(loaded.historical_neighbors && !loaded.progressive_desk);
        assert_eq!(loaded.encode(), historical);
        let old = raw.replace(VERSION, LEGACY);
        let loaded = Journal::decode(&old).unwrap();
        assert!(!loaded.historical_neighbors && !loaded.progressive_desk);
        assert_eq!(loaded.encode(), old);
        assert!(Journal::decode(&raw.replace(VERSION, "other-version")).is_none());
        assert!(Journal::decode(&raw.replace("opt", "start")).is_none());
        assert!(Journal::decode(&raw.replace("opt\t\t1", "scene\t\t9")).is_none());
        assert!(Journal::decode(raw.trim_end_matches("h\n")).is_none());
    }

    #[test]
    fn desk_reveals_are_validated_without_advancing_the_clock() {
        let mut journal = Journal::new(1841);
        journal.time = crate::watch::START_HOUR;
        journal.entries.push(Entry::Action { name: "desk-unfold".into(), id: "supplies".into(), index: 0 });
        let raw = journal.encode();
        assert_eq!(Journal::decode(&raw).unwrap().time, journal.time);
        assert!(Journal::decode(&raw.replace("supplies", "unknown")).is_none());
        assert!(Journal::decode(&raw.replace(VERSION, HISTORICAL)).is_none());
    }

    #[test]
    fn reviewing_strategy_leaves_time_intact_and_is_specific_to_the_new_opening() {
        let mut journal = Journal::new(1841);
        journal.time = crate::watch::START_HOUR;
        for name in ["strategy-open", "strategy-close"] {
            journal.entries.push(Entry::Action { name: name.into(), id: String::new(), index: 0 });
        }
        let raw = journal.encode();
        assert_eq!(Journal::decode(&raw).unwrap().time, journal.time);
        assert!(Journal::decode(&raw.replace(VERSION, PROGRESSIVE)).is_none());
    }
}
