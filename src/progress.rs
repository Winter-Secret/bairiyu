//! 百日局按同一随机种子和实际下达的指令复原。每个推进成功的时辰单独记入。

pub const KEY: &str = "bairiyu.campaign.v1";
const LEGACY: &str = "bairiyu-run-1";
const HISTORICAL: &str = "bairiyu-run-2";
const PROGRESSIVE: &str = "bairiyu-run-3";
const VERSION: &str = "bairiyu-run-4";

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
    pub entries: Vec<Entry>,
}

impl Journal {
    pub fn new(seed: u32) -> Self {
        Self { seed, day: 1, time: 0, signature: 0, historical_neighbors: true, progressive_desk: true, field_first: true, entries: Vec::new() }
    }

    pub fn encode(&self) -> String {
        use std::fmt::Write;
        let version = if self.field_first { VERSION }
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
        let (historical_neighbors, progressive_desk, field_first) = match header.next()? {
            VERSION => (true, true, true),
            PROGRESSIVE => (true, true, false),
            HISTORICAL => (true, false, false),
            LEGACY => (false, false, false),
            _ => return None,
        };
        let seed = header.next()?.parse().ok()?;
        let day = header.next()?.parse().ok()?;
        let time = header.next()?.parse().ok()?;
        let signature = header.next()?.parse().ok()?;
        let start = crate::watch::START_HOUR;
        if header.next().is_some() || !(start..=crate::game::DAYS * 24).contains(&time)
            || !(1..=crate::game::DAYS).contains(&day) { return None; }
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
                    || (matches!(name, "strategy-open" | "strategy-close") && !field_first) { return None; }
                entries.push(Entry::Action { name: name.into(), id: id.into(), index });
            }
        }
        (elapsed == time).then_some(Self { seed, day, time, signature, historical_neighbors, progressive_desk, field_first, entries })
    }
}

pub fn recordable(action: &str) -> bool {
    matches!(action, "personal" | "arrival-skip" | "desk-unfold" | "strategy-open" | "strategy-close" | "field-check" | "field-plan" | "field-guide" | "accounts-read"
        | "county-open" | "county-inspect" | "county-choose"
        | "county-book" | "folio-latest" | "gate-folio" | "county-archive" | "county-close"
        | "gate-prep" | "gate-place" | "gate-end" | "mouth-work" | "scene" | "order-draft" | "guide-order" | "guide-personal"
        | "field-dike" | "council" | "neighbors" | "nb-init" | "nb-full" | "nb-half" | "nb-argue" | "nb-admit"
        | "nb-refuse" | "nb-close" | "lead-go" | "council-close" | "accord-sign" | "favor"
        | "order-stamp" | "order-cancel" | "opt" | "dlgnext" | "dlgskip" | "tutopen" | "tutnext" | "tutdone")
}

fn valid_input(name: &str, id: &str, index: usize) -> bool {
    if id.len() > 80 || index > 100 { return false; }
    match name {
        "scene" | "guide-order" | "guide-personal" | "gate-place" | "nb-init" | "nb-full" | "nb-half" | "nb-argue" | "nb-admit" | "nb-refuse" => index < 3,
        "field-dike" => index < 4,
        "council" => index < 5,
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
    fn writes_and_validates_the_version_and_timeline() {
        let mut journal = Journal::new(1841);
        journal.time = 7;
        journal.signature = 845;
        journal.entries.push(Entry::Action { name: "opt".into(), id: String::new(), index: 1 });
        journal.entries.push(Entry::Hour);
        let raw = journal.encode();
        let current = Journal::decode(&raw).unwrap();
        assert!(current.progressive_desk && current.field_first);
        assert_eq!(current.encode(), raw);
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
