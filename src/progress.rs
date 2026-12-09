//! 百日局按同一随机种子和实际下达的指令复原。每个推进成功的时辰单独记入。

pub const KEY: &str = "bairiyu.campaign.v1";
const VERSION: &str = "bairiyu-run-1";

pub enum Entry {
    Hour,
    Action { name: String, id: String, index: usize },
}

pub struct Journal {
    pub seed: u32,
    pub day: u32,
    pub time: u32,
    pub signature: u64,
    pub entries: Vec<Entry>,
}

impl Journal {
    pub fn new(seed: u32) -> Self {
        Self { seed, day: 1, time: 0, signature: 0, entries: Vec::new() }
    }

    pub fn encode(&self) -> String {
        use std::fmt::Write;
        let mut save = format!("{VERSION}\t{}\t{}\t{}\t{}\n", self.seed, self.day, self.time, self.signature);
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
        if header.next()? != VERSION { return None; }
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
                if !recordable(name) || !valid_input(name, id, index) || fields.next().is_some() { return None; }
                entries.push(Entry::Action { name: name.into(), id: id.into(), index });
            }
        }
        (elapsed == time).then_some(Self { seed, day, time, signature, entries })
    }
}

pub fn recordable(action: &str) -> bool {
    matches!(action, "personal" | "county-open" | "county-inspect" | "county-choose"
        | "county-book" | "folio-latest" | "gate-folio" | "county-archive" | "county-close"
        | "gate-prep" | "gate-place" | "gate-end" | "mouth-work" | "scene" | "order-draft" | "guide-order" | "guide-personal"
        | "field-dike" | "council" | "neighbors" | "nb-full" | "nb-half" | "nb-argue" | "nb-admit"
        | "nb-refuse" | "nb-close" | "lead-go" | "council-close" | "accord-sign" | "favor"
        | "order-stamp" | "order-cancel" | "opt" | "dlgnext" | "dlgskip" | "tutopen" | "tutnext" | "tutdone")
}

fn valid_input(name: &str, id: &str, index: usize) -> bool {
    if id.len() > 80 || index > 100 { return false; }
    match name {
        "scene" | "guide-order" | "guide-personal" | "gate-place" | "nb-full" | "nb-half" | "nb-argue" | "nb-admit" | "nb-refuse" => index < 3,
        "field-dike" => index < 4,
        "council" => index < 5,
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
        assert_eq!(Journal::decode(&raw).unwrap().encode(), raw);
        assert!(Journal::decode(&raw.replace(VERSION, "other-version")).is_none());
        assert!(Journal::decode(&raw.replace("opt", "start")).is_none());
        assert!(Journal::decode(&raw.replace("opt\t\t1", "scene\t\t9")).is_none());
        assert!(Journal::decode(raw.trim_end_matches("h\n")).is_none());
    }
}
