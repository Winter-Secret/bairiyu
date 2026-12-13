//! 南门抢险。运输与步道共用城里的汛簿。

use crate::game::{City, Delta, Kind, Msg};
use crate::watch::{Lane, Watch, Work};

pub const OPEN: u32 = 17;
const GATE_LIMIT: u32 = 20;
const RESCUE_LIMIT: u32 = 21;
const END: u32 = 23;
pub const PEOPLE: u32 = 18;
const BRICK_COST: Delta = Delta { silver: -170.0, labor: -12.0, ..Delta::ZERO };
const BOAT_COST: Delta = Delta { silver: -130.0, labor: -14.0, ..Delta::ZERO };
const WALK_COST: Delta = Delta { labor: -8.0, ..Delta::ZERO };
pub const PREP_HOURS: u32 = 3;
pub const PREP_COST: Delta = Delta { silver: -75.0, labor: -8.0, ..Delta::ZERO };

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Trip {
    Bricks,
    Rescue,
    Boatwoman,
}

impl Trip {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bricks => "南门运砖",
            Self::Rescue => "柳树埠接人",
            Self::Boatwoman => "船娘自行救人",
        }
    }
}

pub struct Operation {
    pub trial: bool,
    pub ready: bool,
    pub finished: bool,
    pub saved: u32,
    pub bricks: bool,
    pub door_flooded: bool,
    pub note: &'static str,
    walk_due: Option<u32>,
    walk_started: bool,
    rescue_done: bool,
}

impl Operation {
    pub fn new(trial: bool, ready: bool) -> Self {
        Self {
            trial, ready, finished: false, saved: 0, bricks: false, door_flooded: false,
            note: "老杜在门洞里举起灯，照见石阶上的水。船娘攥着缆绳：『柳树下还有十八个人。』",
            walk_due: None, walk_started: false, rescue_done: false,
        }
    }

    pub fn brick_hours(&self) -> u32 {
        if self.ready { 1 } else { 2 }
    }

    pub fn lack(&self, i: usize, city: &City, watch: &Watch) -> Option<&'static str> {
        let hour = watch.hour();
        match i {
            0 if self.bricks => Some("砖已卸到南门"),
            0 if hour + self.brick_hours() > END => Some("今晚已赶不及"),
            1 if hour + 3 > RESCUE_LIMIT => Some("赶不上柳树埠断路"),
            1 if self.rescue_done || self.saved == PEOPLE => Some("这趟已接过人"),
            2 if self.walk_started || self.saved == PEOPLE => Some("步道已有人引路"),
            2 if hour + 2 > RESCUE_LIMIT => Some("北坡水太深，来不及走完"),
            0 | 1 if watch.busy(Lane::Boat) => Some("渡船还没靠岸"),
            0 => shortfall(city, BRICK_COST),
            1 => shortfall(city, BOAT_COST),
            2 => shortfall(city, WALK_COST),
            _ => Some("无此去处"),
        }
    }

    pub fn dispatch(&mut self, i: usize, city: &mut City, watch: &mut Watch) -> Option<Msg> {
        if self.finished || self.lack(i, city, watch).is_some() { return None; }
        let (cost, line) = match i {
            0 => {
                watch.issue(Lane::Boat, self.brick_hours(), Work::Gate(Trip::Bricks));
                (BRICK_COST, "老杜在南门点灯。船娘解缆，去装堵门的砖。")
            }
            1 => {
                self.rescue_done = true;
                watch.issue(Lane::Boat, 3, Work::Gate(Trip::Rescue));
                (BOAT_COST, "船娘朝柳树埠摇桨。你拨人跟船，准备背老人下岸。")
            }
            2 => {
                self.walk_started = true;
                self.walk_due = Some(watch.time + 2);
                (WALK_COST, "里正带人去北坡拉绳。能走的人先沿绳往高处挪。")
            }
            _ => return None,
        };
        city.apply(&cost);
        self.note = line;
        Some(Msg::new(Kind::Info, line))
    }

    pub fn land(&mut self, trip: Trip, city: &mut City) -> Msg {
        let line = match trip {
            Trip::Bricks => {
                self.bricks = true;
                city.sections[3].wet = (city.sections[3].wet - 10.0).max(0.0);
                if self.door_flooded {
                    "老杜把砖塞进门洞。水止住了，门背后的巷子已经进水。"
                } else {
                    "砖刚垒到第二道，水撞上来。老杜回头喊了一句：门堵住了。"
                }
            }
            Trip::Rescue => {
                self.shelter(city, PEOPLE);
                "最后一个孩子被托上高地。船娘数了一遍，柳树埠的人都过来了。"
            }
            Trip::Boatwoman => {
                self.shelter(city, 6);
                "船娘没等批文，自己用小船带回六个。临走时岸上还亮着灯。"
            }
        };
        self.note = line;
        Msg::new(Kind::Good, line)
    }

    fn shelter(&mut self, city: &mut City, count: u32) {
        let new = count.min(PEOPLE - self.saved);
        self.saved += new;
        city.sheltered += f64::from(new);
    }

    pub fn tick(&mut self, city: &mut City, watch: &mut Watch) -> Vec<Msg> {
        let hour = watch.hour();
        let mut news = Vec::new();
        if self.walk_due == Some(watch.time) {
            self.walk_due = None;
            let before = self.saved;
            self.shelter(city, 8);
            self.note = if self.saved > before {
                "里正带八个能走的人上了高地。柳树埠余下的人得靠船。"
            } else {
                "里正收了北坡的绳，见柳树埠的人都已乘船上岸。"
            };
            news.push(Msg::new(Kind::Good, self.note));
        }
        if hour == 19 && !self.rescue_done && !watch.busy(Lane::Boat) {
            self.rescue_done = true;
            watch.issue(Lane::Boat, 2, Work::Gate(Trip::Boatwoman));
            self.note = "接人的差牌还没到。船娘自己解了缆，打算先接近水边的几个人。";
            news.push(Msg::new(Kind::Warn, self.note));
        }
        if hour == GATE_LIMIT && !self.bricks {
            self.door_flooded = true;
            city.flood = city.flood.max(2.0);
            city.sections[3].wet = (city.sections[3].wet + 10.0).min(100.0);
            self.note = "水翻进门洞，顺着低处漫入街巷。砖再送到，也只能挡住后续来水。";
            news.push(Msg::new(Kind::Warn, self.note));
        }
        if hour == RESCUE_LIMIT && self.saved < PEOPLE {
            self.note = "北坡和柳树埠的来路都断了。还有人留在对岸。";
            news.push(Msg::new(Kind::Warn, self.note));
        }
        if hour == END || (self.bricks && self.saved == PEOPLE) {
            self.finished = true;
            let morale = if self.saved == PEOPLE { 4.0 } else if self.saved >= 8 { 1.0 } else { -4.0 };
            city.apply(&Delta { morale, ..Delta::ZERO });
            if self.saved == PEOPLE {
                city.shift_fac("流民", 4.0);
            } else {
                city.mark("ev_gate_cry", 4);
                city.shift_fac("流民", -3.0);
            }
            if self.bricks && !self.door_flooded { city.shift_fac("河工", 3.0); }
            news.push(Msg::new(Kind::Info, format!(
                "南门抢险结报：{}人到了高地。{}",
                self.saved, self.door_note()
            )));
        }
        news
    }

    pub fn door_note(&self) -> &'static str {
        match (self.bricks, self.door_flooded) {
            (true, false) => "南门在漫水前堵住了。",
            (true, true) => "南门已堵，低巷积水。",
            (false, true) => "南门低巷进水，门洞尚未堵住。",
            (false, false) => "门洞尚未堵住。",
        }
    }

    pub fn walking(&self) -> bool {
        self.walk_due.is_some()
    }
}

pub fn shortfall(city: &City, cost: Delta) -> Option<&'static str> {
    if city.silver < -cost.silver { Some("银两不足") }
    else if city.labor < -cost.labor { Some("夫役不足") }
    else { None }
}
