//! 现场、经手人和差务回执共用汛情的时钟。

use crate::game::{City, Delta, Kind, Msg, DAYS};
use crate::magistrate::Task;
use crate::watch::{Lane, Watch, Work};

#[path = "story_cases.rs"]
mod content;
pub use content::CASES;

pub const PLACES: [&str; 3] = ["堤上", "衙内", "市井"];

#[derive(Clone, Copy)]
pub enum Effect {
    Verify,
    Brace(usize, f64),
    Route,
    Relief(f64, f64),
    Grain(f64),
    Price(f64),
    Crew(f64),
    Care(f64),
    Trust(&'static str, f64),
    Register,
    Pay,
}

#[derive(Clone, Copy)]
pub struct Order {
    pub label: &'static str,
    pub lane: Lane,
    pub hours: u32,
    pub silver: u32,
    pub grain: u32,
    pub crew: u32,
    pub effect: Effect,
    pub receipt: &'static str,
}

#[derive(Clone, Copy)]
pub struct Source {
    pub label: &'static str,
    pub url: &'static str,
}

pub struct Case {
    pub id: usize,
    pub title: &'static str,
    pub place: u8,
    pub start: u32,
    pub end: u32,
    pub notice: &'static str,
    pub actor: &'static str,
    pub line: &'static str,
    pub exhibit: &'static str,
    pub finding: &'static str,
    pub map: &'static str,
    pub source: Source,
    pub related: &'static [usize],
    pub missed: &'static str,
    pub options: [Order; 3],
}

pub fn find(id: usize) -> Option<&'static Case> {
    CASES.get(id.checked_sub(1)?).filter(|case| case.id == id)
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Dormant,
    Open { due: u32 },
    Working(usize),
    Done(usize),
    Missed,
}

#[derive(Clone)]
pub struct Story {
    status: [Status; 34],
    examined: [bool; 34],
    pub selected: Option<usize>,
    last_notice: u32,
    pub surveyed: bool,
    pub route: bool,
    pub registered: bool,
    crew_arrears: bool,
    crew_withheld: bool,
    boat_arrears: bool,
}

impl Default for Story {
    fn default() -> Self {
        Self {
            status: [Status::Dormant; 34], examined: [false; 34], selected: None,
            last_notice: 0, surveyed: false, route: false, registered: false,
            crew_arrears: false, crew_withheld: false, boat_arrears: false,
        }
    }
}

impl Story {
    pub fn state(&self, case: &Case) -> Status { self.status[case.id - 1] }

    pub fn examined(&self, case: &Case) -> bool { self.examined[case.id - 1] }

    #[cfg(feature = "campaign-playtest")]
    pub fn open_review(&mut self, case: &Case, due: u32) {
        self.status[case.id - 1] = Status::Open { due };
    }

    pub fn inspect(&mut self, case: &Case) {
        self.examined[case.id - 1] = true;
    }

    pub fn note_personal(&mut self, task: Task, outcome: Kind) {
        if matches!(outcome, Kind::Bad | Kind::Big) { return; }
        if matches!(task, Task::Survey(2)) { self.surveyed = true; }
    }

    pub fn arrears(&self) -> bool { self.crew_arrears || self.boat_arrears }

    pub fn morning_roll(&self, city: &mut City) {
        if self.crew_withheld { city.apply(&Delta { labor: -12.0, ..Delta::ZERO }); }
    }

    fn done(&self, id: usize) -> bool {
        let Some(case) = find(id) else { return false; };
        matches!(self.state(case), Status::Done(_))
    }

    fn ready(&self, case: &Case, city: &City) -> bool {
        if city.day < case.start || city.day > case.end || self.state(case) != Status::Dormant {
            return false;
        }
        match case.id {
            2 => self.surveyed || city.day >= 6,
            4 => city.breach > 0 || city.day >= 19,
            5 => city.breach > 0 || city.water / city.dike > 0.78 || city.day >= 57,
            6 => self.done(5) || city.breach > 0 || city.day >= 62,
            8 => self.done(7) || city.price >= 0.7 || city.day >= 31,
            11 => (self.done(7) && (self.arrears() || city.price > 0.7)) || city.day >= 65,
            13 => self.done(12) || city.day >= 25,
            14 => self.done(13) || city.day >= 33,
            16 => city.plague > 9.0 || city.day >= 51,
            18 => self.done(17) || self.done(16) || city.day >= 73,
            20 => city.flood > 0.0 || self.done(19) || city.day >= 48,
            21 => self.done(19) || self.done(20) || city.day >= 59,
            23 => self.done(20) || city.day >= 68,
            25 => self.crew_arrears || self.done(24) || city.day >= 52,
            28 => self.done(27) || city.day >= 83,
            30 => self.crew_arrears || self.done(24) || city.day >= 90,
            _ => true,
        }
    }

    pub fn tick(&mut self, city: &mut City, time: u32) -> Vec<Msg> {
        let mut notes = Vec::new();
        for case in CASES {
            let Status::Open { due } = self.state(case) else { continue; };
            if time < due { continue; }
            self.status[case.id - 1] = Status::Missed;
            match case.id {
                1 => city.sections[2].hazard = (city.sections[2].hazard + 0.10).min(1.0),
                3 => { city.south_gate_sealed = true; city.shift_fac("流民", -4.0); }
                5 => {
                    city.sections[0].hazard = (city.sections[0].hazard + 0.16).min(1.0);
                    city.sections[1].hazard = (city.sections[1].hazard + 0.12).min(1.0);
                }
                7 | 11 => city.price = (city.price + 0.08).min(1.4),
                12 | 13 | 17 => city.apply(&Delta { morale: -1.5, plague: 1.2, ..Delta::ZERO }),
                19 | 21 => city.shift_fac("河工", -4.0),
                24 => {
                    self.crew_withheld = true;
                    city.apply(&Delta { labor: -12.0, ..Delta::ZERO });
                }
                33 => city.shift_fac("农户", -2.0),
                _ => {}
            }
            notes.push(Msg::new(Kind::Warn, format!("{} · {}", case.title, case.missed)));
        }

        // 每日送来至多一件新差务。候选按实际期限排序，夜间留出已约班次。
        if self.last_notice == city.day || !(6..=16).contains(&(time % 24)) {
            return notes;
        }
        if let Some(case) = CASES.iter().filter(|case| self.ready(case, city))
            .min_by_key(|case| (case.end, case.start, case.id)) {
            let end_of_window = case.end * 24;
            let due = (time + self.window(case)).min(end_of_window);
            self.status[case.id - 1] = Status::Open { due };
            if case.id == 24 { self.crew_arrears = true; }
            self.last_notice = city.day;
            notes.push(Msg::new(Kind::Info, format!("{}来报 · {}：{}", PLACES[case.place as usize], case.actor, case.notice)));
        }
        notes
    }

    fn window(&self, case: &Case) -> u32 {
        match case.id {
            1 | 3 => 48,
            5 | 6 => 30,
            21 if self.boat_arrears => 32,
            _ => 72,
        }
    }

    pub fn lack(&self, case: &Case, index: usize, city: &City, watch: &Watch) -> Option<&'static str> {
        let Some(order) = case.options.get(index) else { return Some("此差已改"); };
        let Status::Open { due } = self.state(case) else { return Some("此件已交办或归卷"); };
        if index == 0 && !self.examined(case) { Some("先查看现场凭证") }
        else if watch.busy(order.lane) {
            Some(if order.lane == Lane::Magistrate { "你正在亲办另一件事" } else { "这班正在办别的差" })
        }
        else if watch.time + self.duration(case, order) > due { Some("来不及在限内办完") }
        else if case.id == 5 && index == 0 && city.bundles == 0 { Some("险段先要一垛秸料") }
        else if city.silver < f64::from(self.silver(case, order)) { Some("库银不足") }
        else if city.grain < f64::from(order.grain) { Some("仓粮不足") }
        else if city.labor < f64::from(order.crew) { Some("在岗夫役不足") }
        else { None }
    }

    pub fn duration(&self, case: &Case, order: &Order) -> u32 {
        let travel = if order.lane == Lane::Boat { u32::from(!self.route) + u32::from(self.boat_arrears) } else { 0 };
        let trace = u32::from(case.id == 17 && !self.registered);
        order.hours + travel + trace
    }

    pub fn silver(&self, case: &Case, order: &Order) -> u32 {
        if matches!(order.effect, Effect::Pay) && ((case.id == 21 && !self.boat_arrears)
            || (case.id == 30 && !self.crew_arrears)) { 0 } else { order.silver }
    }

    pub fn start(&mut self, case: &Case, index: usize, city: &mut City, watch: &mut Watch) -> Result<Msg, &'static str> {
        if let Some(reason) = self.lack(case, index, city, watch) { return Err(reason); }
        let order = case.options[index];
        if case.id == 5 && index == 0 { city.bundles -= 1; }
        city.apply(&Delta { silver: -f64::from(self.silver(case, &order)), grain: -f64::from(order.grain), labor: -f64::from(order.crew), ..Delta::ZERO });
        let hours = self.duration(case, &order);
        watch.issue(order.lane, hours, Work::CountyCase(case.id, index));
        self.status[case.id - 1] = Status::Working(index);
        self.selected = None;
        let note = if order.lane == Lane::Magistrate {
            format!("你着手办理「{}」，约 {hours} 小时办完。", order.label)
        } else { format!("{}领差 · {}。待实办回报。", order.lane.word(), order.label) };
        Ok(Msg::new(Kind::Info, note))
    }

    pub fn preview(&self, case: &Case, index: usize, city: &City) -> City {
        let mut copy = city.clone();
        let mut story = self.clone();
        story.status[case.id - 1] = Status::Working(index);
        story.finish(case.id, index, &mut copy, false);
        copy
    }

    pub fn finish(&mut self, id: usize, index: usize, city: &mut City, same_day: bool) -> Msg {
        let case = find(id).expect("县务必须来自现有案件");
        if self.state(case) != Status::Working(index) {
            return Msg::new(Kind::Info, "回执已收过一份。");
        }
        let order = case.options[index];
        // 子正前的到位工班退回当日可派名册，跨日则由常规点卯刷新名册。
        if same_day { city.apply(&Delta { labor: f64::from(order.crew), ..Delta::ZERO }); }
        self.status[id - 1] = Status::Done(index);
        match order.effect {
            Effect::Verify => {
                if id == 1 { self.surveyed = true; }
                city.report = (city.report + 2).min(4);
            }
            Effect::Brace(bank, height) => {
                let cap = city.dike_cap();
                let section = &mut city.sections[bank];
                section.hazard = (section.hazard - 0.17).max(0.0);
                section.wet = (section.wet - 7.0).max(0.0);
                section.dike = (section.dike + height).min(cap);
                city.sync();
            }
            Effect::Route => self.route = true,
            Effect::Relief(count, calm) => {
                city.sheltered += count;
                city.apply(&Delta { morale: calm, ..Delta::ZERO });
            }
            Effect::Grain(grain) => city.apply(&Delta { grain, ..Delta::ZERO }),
            Effect::Price(reduction) => city.price = (city.price - reduction).max(0.12),
            Effect::Crew(people) => city.apply(&Delta { labor: people, ..Delta::ZERO }),
            Effect::Care(care) => city.apply(&Delta { plague: -care, ..Delta::ZERO }),
            Effect::Trust(faction, trust) => city.shift_fac(faction, trust),
            Effect::Register => self.registered = true,
            Effect::Pay => {
                if id == 21 { self.boat_arrears = false; }
                if id == 24 || id == 30 {
                    self.crew_arrears = false;
                    if self.crew_withheld {
                        self.crew_withheld = false;
                        city.apply(&Delta { labor: 12.0, ..Delta::ZERO });
                    }
                }
            }
        }
        if id == 24 && index == 2 {
            self.crew_withheld = true;
            city.apply(&Delta { labor: -12.0, ..Delta::ZERO });
        }
        if id == 3 && index < 2 { city.south_gate_sealed = true; }
        if (id, index) == (13, 1) { city.record_porridge(); }
        if id == 19 && index == 1 { self.boat_arrears = true; }
        if id == 21 && !matches!(order.effect, Effect::Pay) && self.boat_arrears {
            return Msg::new(Kind::Info, format!("{}　船脚旧欠仍在账上。", order.receipt));
        }
        Msg::new(Kind::Good, order.receipt)
    }

    pub fn handover(&self, day: u32) -> String {
        let groups: [(&str, &[usize]); 4] = [
            ("堤防与渡路", &[1, 2, 3, 4, 5, 6, 19, 21, 29, 31, 33]),
            ("迁避与赈护", &[12, 13, 14, 15, 16, 17, 18, 20, 22, 23]),
            ("米粮与工价", &[7, 8, 9, 10, 11, 24, 25, 26, 30]),
            ("田册与申诉", &[27, 28, 34]),
        ];
        let mut html = String::from("<section class=\"county-handover\"><h2>交给下一班</h2><dl>");
        for (text, ids) in groups {
            let active = ids.iter().filter_map(|i| find(*i)).filter(|c| self.state(c) != Status::Dormant).collect::<Vec<_>>();
            let done = active.iter().filter(|c| matches!(self.state(c), Status::Done(_))).count();
            let pending = active.iter().rev().filter(|c| !matches!(self.state(c), Status::Done(_)))
                .take(2).map(|c| c.title).collect::<Vec<_>>().join("、");
            use std::fmt::Write;
            let _ = write!(html, "<div><dt>{text}</dt><dd>{done} 件已验{}{} </dd></div>",
                if pending.is_empty() { "" } else { " · 仍待接手：" }, pending);
        }
        html.push_str("</dl>");
        if let Some(case) = find(32) {
            if let Status::Done(index) = self.state(case) {
                use std::fmt::Write;
                let _ = write!(html, "<p>{}</p>", case.options[index].receipt);
            }
        }
        let records = [
            (self.route && self.done(4) && self.done(19) && self.done(21) && !self.boat_arrears, "水路验签"),
            (self.registered && self.done(13) && self.done(17) && self.done(18), "照名寻归"),
            (self.done(24) && self.done(25) && self.done(30) && !self.crew_arrears, "各有签领"),
        ];
        let titles = records.into_iter().filter_map(|(earned, name)| earned.then_some(name)).collect::<Vec<_>>();
        if !titles.is_empty() {
            use std::fmt::Write;
            let _ = write!(html, "<p>百日记功 · {}</p>", titles.join("、"));
        }
        if self.arrears() { html.push_str("<p>尚有船脚或工钱未销，请县丞续核。</p>"); }
        if day >= DAYS { html.push_str("<p>史料后记 · 祥符决口的合龙记录在次年，百日交接与后续河工各有始末。</p>"); }
        html.push_str("</section>");
        html
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(story: &mut Story, id: usize, time: u32) -> &'static Case {
        story.status[id - 1] = Status::Open { due: time + 24 };
        find(id).unwrap()
    }

    fn finish_one(story: &mut Story, city: &mut City, watch: &mut Watch) {
        while !watch.jobs.is_empty() {
            for job in watch.tick() {
                if let Work::CountyCase(id, index) = job.work {
                    story.finish(id, index, city, job.start / 24 == watch.time / 24);
                }
            }
        }
    }

    #[test]
    fn all_case_windows_can_deliver() {
        let mut city = City::new(1841);
        let mut story = Story::default();
        for day in 1..=100 {
            city.day = day;
            story.tick(&mut city, (day - 1) * 24 + 6);
        }
        assert_eq!(CASES.len(), 34);
        for (index, case) in CASES.iter().enumerate() {
            assert_eq!(case.id, index + 1);
            assert!(case.related.iter().all(|id| find(*id).is_some()));
            assert!(story.state(case) != Status::Dormant, "{} stayed dormant", case.id);
        }
    }

    #[test]
    fn shared_boat_and_inspection_are_enforced() {
        let (mut story, mut city, mut watch) = (Story::default(), City::new(1841), Watch::new());
        let course = open(&mut story, 4, watch.time);
        let supply = open(&mut story, 9, watch.time);
        assert!(story.start(course, 0, &mut city, &mut watch).is_err());
        story.inspect(course);
        story.start(course, 0, &mut city, &mut watch).unwrap();
        assert_eq!(story.lack(supply, 1, &city, &watch), Some("这班正在办别的差"));
        assert!(!story.route);
        finish_one(&mut story, &mut city, &mut watch);
        assert!(story.route);
        assert_eq!(story.duration(supply, &supply.options[0]), 6);
        assert!(story.lack(supply, 1, &city, &watch).is_none());
    }

    #[test]
    fn missing_wages_cost_workers_until_actual_payment() {
        let (mut story, mut city, mut watch) = (Story::default(), City::new(1841), Watch::new());
        city.day = 40;
        let available = city.labor;
        let wages = open(&mut story, 24, watch.time);
        story.crew_arrears = true;
        story.boat_arrears = true;
        watch.time += 24;
        story.tick(&mut city, watch.time);
        assert!(story.state(wages) == Status::Missed);
        assert_eq!(city.labor, available - 12.0);
        city.labor = 40.0;
        story.morning_roll(&mut city);
        assert_eq!(city.labor, 28.0);
        let audit = open(&mut story, 30, watch.time);
        story.inspect(audit);
        story.start(audit, 0, &mut city, &mut watch).unwrap();
        let silver = city.silver;
        finish_one(&mut story, &mut city, &mut watch);
        assert_eq!(city.silver, silver);
        assert_eq!(city.labor, 40.0);
        assert!(!story.crew_arrears && story.boat_arrears);
        assert!(story.start(audit, 0, &mut city, &mut watch).is_err());
    }

    #[test]
    fn recording_addresses_changes_later_visits() {
        let (mut story, mut city, mut watch) = (Story::default(), City::new(1841), Watch::new());
        let kitchen = open(&mut story, 12, watch.time);
        let bowls = find(17).unwrap();
        assert_eq!(story.duration(bowls, &bowls.options[0]), 3);
        story.inspect(kitchen);
        story.start(kitchen, 0, &mut city, &mut watch).unwrap();
        finish_one(&mut story, &mut city, &mut watch);
        assert_eq!(story.duration(bowls, &bowls.options[0]), 2);
    }

    #[test]
    fn ignored_relief_falls_through_to_resident_action() {
        let (mut story, mut city, mut watch) = (Story::default(), City::new(1841), Watch::new());
        city.day = 21;
        let kitchen = open(&mut story, 12, watch.time);
        let morale = city.morale;
        watch.time += 24;
        let notes = story.tick(&mut city, watch.time);
        assert!(notes.iter().any(|note| note.text.contains("旧票持有人仍有漏接")));
        assert!(story.state(kitchen) == Status::Missed);
        assert!(city.morale < morale);
        assert!(story.start(kitchen, 0, &mut city, &mut watch).is_err());
        assert!(story.handover(city.day).contains(kitchen.title));
    }

    #[test]
    fn ignoring_city_duties_does_not_defend_the_city() {
        for seed in [1841, 303, 100] {
            let mut city = City::new(seed);
            let mut story = Story::default();
            for time in 6..=DAYS * 24 {
                let hour = time % 24;
                city.water_hour(hour);
                city.river_risk();
                if hour == 0 && city.ending.is_none() { city.end_day(); }
                if city.ending.is_some() { break; }
                story.tick(&mut city, time);
            }
            assert!(city.ending.is_some_and(|ending| !ending.win), "passive seed {seed}");
        }
    }
}
