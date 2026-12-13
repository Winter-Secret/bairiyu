//! 24 小时汛簿：差事、船班和报信共用一条时间线。
use crate::game::{City, OrderTicket, ORDERS, SEC_NAMES};
use crate::gate::{self, Trip};
use crate::magistrate::{Desk, Task};

pub const START_HOUR: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane { Dike, Boat, Office, Magistrate }
impl Lane {
    pub fn word(self) -> &'static str {
        match self { Self::Dike => "河工", Self::Boat => "渡船", Self::Office => "差房", Self::Magistrate => "你亲办" }
    }
    pub fn css(self) -> &'static str {
        match self { Self::Dike => "dike", Self::Boat => "boat", Self::Office => "office", Self::Magistrate => "magistrate-lane" }
    }
}
pub const LANES: [Lane; 4] = [Lane::Dike, Lane::Boat, Lane::Office, Lane::Magistrate];

#[derive(Clone, Copy)]
pub struct Spec { pub lane: Lane, pub hours: u32 }
pub fn spec(id: &str) -> Spec {
    use Lane::*;
    let (lane,hours) = match id {
        "dike" => (Dike, 5), "inspect" => (Dike, 2),
        "dredge" => (Dike, 7), "canal" => (Dike, 6), "bury" => (Dike, 4),
        "buygrain" => (Boat, 8), "buyfascines" => (Boat, 7), "relocate" => (Boat, 5), "tribute" => (Boat, 6),
        "granary" => (Office, 3), "porridge" => (Office, 3), "medicine" => (Office, 3),
        "conscript" => (Office, 2), "levy" => (Office, 4), "sacrifice" => (Office, 2),
        "report" => (Office, 3), "relief" => (Office, 8), _ => (Office, 1),
    };
    Spec {lane,hours}
}

pub fn field_lane(task: Task) -> Option<Lane> {
    match task {
        Task::Brace(_) => Some(Lane::Dike),
        Task::StoreGrain | Task::OpenReserve | Task::ServePorridge | Task::SplitQueue => Some(Lane::Office),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub enum Work {
    Order(OrderTicket), Gate(Trip), GatePrep, StoryOrder(&'static str, &'static str, usize),
    Mouth(u8, u32, usize), Personal(Task), FieldOrder(Task), CountyCase(usize, usize), NeighborAid(crate::neighbors::Aid),
}

impl Work {
    pub fn crew(self) -> f64 {
        match self {
            Self::Order(order) => order.def.labor,
            Self::StoryOrder(id, _, choice) => (-crate::events::get(id).opts[choice].d.labor).max(0.0),
            Self::Mouth(stage, _, _) => crate::game::City::mouth_crew(stage),
            Self::Personal(task) | Self::FieldOrder(task) => task.crew(),
            Self::CountyCase(id, choice) => crate::story::find(id).map_or(0.0, |case| f64::from(case.options[choice].crew)),
            Self::NeighborAid(aid) => aid.labor(),
            Self::Gate(_) | Self::GatePrep => 0.0, // 南门差事限当夜，不跨子正。
        }
    }
}

#[derive(Clone, Copy)]
pub struct Job { pub lane: Lane, pub work: Work, pub start: u32, pub due: u32, pub receipt: Option<usize> }
impl Job {
    pub fn returns_crew_at(self, time: u32) -> bool {
        self.start / 24 != time / 24 || matches!(self.work, Work::NeighborAid(_) | Work::StoryOrder(_, _, _))
    }

    pub fn name(self) -> &'static str {
        match self.work {
            Work::Gate(trip) => trip.name(),
            Work::GatePrep => "转砖近埠",
            Work::StoryOrder(_, name, _) => name,
            Work::NeighborAid(aid) => aid.work().map_or("邻县覆函", |(_, _, name)| name),
            Work::Mouth(0,_,_) => "挂缆合龙",
            Work::Mouth(_,_,_) => "填漏压实",
            Work::Personal(task) | Work::FieldOrder(task) => task.name(),
            Work::CountyCase(id, _) => crate::story::find(id).map_or("县务", |case| case.title),
            Work::Order(o) => ORDERS.iter().find(|r| r.id == o.def.id).map_or("差事", |r| r.name),
        }
    }
    pub fn place(self) -> Option<&'static str> {
        match self.work {
            Work::Gate(_) | Work::GatePrep => Some("南门"),
            Work::StoryOrder("xiangfu_supply", _, _) => Some("朱仙镇"),
            Work::StoryOrder("shared_ferry", _, _) => Some("县埠"),
            Work::StoryOrder("crack", _, _) => Some("北堤"),
            Work::StoryOrder(_, _, _) => None,
            Work::NeighborAid(aid) => Some(crate::neighbors::county_word(aid.county)),
            Work::Mouth(_,_,i) => SEC_NAMES.get(i).copied(),
            Work::Personal(task) | Work::FieldOrder(task) => task.bank().and_then(|i| SEC_NAMES.get(i).copied()),
            Work::CountyCase(id, _) => crate::story::find(id).map(|case| crate::story::PLACES[case.place as usize]),
            Work::Order(o) => o.target.and_then(|i| SEC_NAMES.get(i).copied()),
        }
    }
    pub fn target(self) -> Option<usize> {
        match self.work {
            Work::Order(o) => o.target,
            Work::Mouth(_,_,i) => Some(i),
            Work::FieldOrder(task) => task.bank(),
            _ => None,
        }
    }
    pub fn progress(self, now: u32) -> f32 {
        ((now.saturating_sub(self.start)) as f32 / (self.due-self.start).max(1) as f32).clamp(0.0, 1.0)
    }
}

pub struct Watch { pub time: u32, pub jobs: Vec<Job> }
impl Watch {
    pub fn new() -> Self { Self { time: START_HOUR, jobs: Vec::new() } }
    pub fn hour(&self) -> u32 { self.time % 24 }
    pub fn active(&self,lane:Lane) -> Option<Job> { self.jobs.iter().copied().find(|j| j.lane == lane) }
    pub fn busy(&self, lane: Lane) -> bool { self.active(lane).is_some() }
    pub fn field_lack(&self, task: Task, city: &City, desk: &Desk) -> Option<&'static str> {
        let Some(lane) = field_lane(task) else { return Some("请亲自核验"); };
        desk.unavailable(task, city).or_else(|| {
            if city.ap == 0 { Some("今日差令已用完") }
            else if self.busy(lane) { Some("经办人尚未回差") }
            else { None }
        })
    }
    pub fn issue(&mut self, lane: Lane, hours: u32, work: Work) {
        debug_assert!(!self.busy(lane));
        self.jobs.push(Job { lane, work, start: self.time, due: self.time+hours.max(1), receipt: None });
    }
    pub fn occupied_crew(&self) -> f64 { self.jobs.iter().map(|job| job.work.crew()).sum() }
    pub fn link_receipt(&mut self, lane: Lane, receipt: usize) {
        if let Some(job) = self.jobs.iter_mut().find(|job| job.lane == lane) { job.receipt = Some(receipt); }
    }
    pub fn tick(&mut self) -> Vec<Job> {
        self.time += 1;
        let mut due = Vec::new();
        self.jobs.retain(|j| { if j.due <= self.time { due.push(*j); false } else { true } });
        due
    }
}
pub fn bell(h: u32) -> &'static str {
    match h {0..=4=>"深更",5..=6=>"拂晓",7..=10=>"晨",11..=13=>"日中",
    14..=16=>"午后",17..=18=>"向晚",19..=21=>"初更",_=>"夜深"}
}
pub fn schedule(day: u32) -> u32 {
    match day {1=>START_HOUR,4=>6,8=>8,12=>gate::OPEN,14=>16,20=>10,24=>9,34=>11,
    40=>7,44=>15,58=>19,70=>21,84=>14,94=>18,_=>9}
}
