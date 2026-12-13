//! 现场核验与依核验拟定的差务。

use crate::game::{City, Delta, Kind, Msg, SEC_NAMES};

const RESERVE_LOAD: f64 = 300.0;
const RELIEF_GRAIN: f64 = 220.0;

#[derive(Clone, Copy)]
pub enum Task {
    Survey(usize),
    Brace(usize),
    CountGrain,
    StoreGrain,
    OpenReserve,
    VisitShelter,
    ServePorridge,
    SplitQueue,
}

impl Task {
    pub fn from_action(id: &str, bank: usize) -> Option<Self> {
        match id {
            "survey" if bank < SEC_NAMES.len() => Some(Self::Survey(bank)),
            "brace" if bank < SEC_NAMES.len() => Some(Self::Brace(bank)),
            "count" => Some(Self::CountGrain),
            "store" => Some(Self::StoreGrain),
            "release" => Some(Self::OpenReserve),
            "visit" => Some(Self::VisitShelter),
            "porridge" => Some(Self::ServePorridge),
            "queue" => Some(Self::SplitQueue),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Survey(_) => "亲勘堤脚",
            Self::Brace(_) => "护住险脚",
            Self::CountGrain => "清点仓粮",
            Self::StoreGrain => "留高仓粮",
            Self::OpenReserve => "启高仓",
            Self::VisitShelter => "走访粥棚",
            Self::ServePorridge => "添一锅急粥",
            Self::SplitQueue => "分棚错队",
        }
    }

    pub fn hours(self) -> u32 {
        match self {
            Self::Brace(_) | Self::StoreGrain | Self::SplitQueue => 2,
            _ => 1,
        }
    }

    pub fn place(self) -> u8 {
        match self {
            Self::Survey(_) | Self::Brace(_) => 0,
            Self::CountGrain | Self::StoreGrain | Self::OpenReserve => 1,
            _ => 2,
        }
    }

    pub fn bank(self) -> Option<usize> {
        match self {
            Self::Survey(i) | Self::Brace(i) => Some(i),
            _ => None,
        }
    }

    pub fn cost(self) -> Delta {
        match self {
            Self::Brace(_) => Delta { silver: -45.0, labor: -6.0, ..Delta::ZERO },
            Self::StoreGrain => Delta { grain: -RESERVE_LOAD, labor: -6.0, ..Delta::ZERO },
            Self::ServePorridge => Delta { grain: -RELIEF_GRAIN, labor: -5.0, ..Delta::ZERO },
            Self::SplitQueue => Delta { labor: -8.0, ..Delta::ZERO },
            _ => Delta::ZERO,
        }
    }

    pub fn crew(self) -> f64 { -self.cost().labor }

    pub fn prerequisite(self) -> Option<Self> {
        match self {
            Self::Brace(i) => Some(Self::Survey(i)),
            Self::StoreGrain => Some(Self::CountGrain),
            Self::ServePorridge | Self::SplitQueue => Some(Self::VisitShelter),
            _ => None,
        }
    }

    fn observation_slot(self) -> Option<usize> {
        match self {
            Self::Survey(i) => Some(i),
            Self::CountGrain => Some(SEC_NAMES.len()),
            Self::VisitShelter => Some(SEC_NAMES.len() + 1),
            _ => None,
        }
    }

    pub fn is_observation(self) -> bool { self.observation_slot().is_some() }

    pub fn action_id(self) -> &'static str {
        match self {
            Self::Survey(_) => "survey",
            Self::Brace(_) => "brace",
            Self::CountGrain => "count",
            Self::StoreGrain => "store",
            Self::OpenReserve => "release",
            Self::VisitShelter => "visit",
            Self::ServePorridge => "porridge",
            Self::SplitQueue => "queue",
        }
    }

    pub fn field_subject(self) -> String {
        self.bank().map_or_else(|| self.name().into(), |i| format!("{} · {}", SEC_NAMES[i], self.name()))
    }
}

#[derive(Default)]
pub struct Desk {
    pub last_patrol: Option<u32>,
    shelter_seen: f64,
    flood_seen: f64,
    pub surveyed: [u32; 4],
    pub braced: [u32; 4],
    pub counted: u32,
    pub visited: u32,
    pub(crate) relieved: u32,
    pub(crate) separated: u32,
    pub reserve: f64,
    pub notes: [Option<(u32, String)>; 3],
    observations: [Option<(u32, String)>; SEC_NAMES.len() + 2],
}

fn open_breach(city: &City, i: usize) -> bool {
    city.breach > 0 && city.breach_sec == i && city.mouth < 3
}

fn needs_brace(city: &City, i: usize) -> bool {
    let bank = &city.sections[i];
    bank.hazard >= 0.15 || bank.wet >= 35.0 || bank.dike - city.pressure(i) < 0.36
}

fn shelter_food_pressure(city: &City) -> Option<&'static str> {
    if city.flood > 0.0 {
        Some("城内积水未退，赈棚宜多备一锅")
    } else if city.sheltered > 0.0 {
        Some("高处已有安置人口，赈棚宜多备一锅")
    } else if city.morale < 56.0 {
        Some("城中民心走低，赈棚可添一锅应急")
    } else {
        None
    }
}

fn shelter_queue_risk(city: &City) -> Option<&'static str> {
    if city.flood > 0.0 {
        Some("积水未退，可增设队列，减少领粥时的接触")
    } else if city.midseason_relief && city.shelter_is_crowded() {
        Some("高地安置已超过全城人口的 5%，可先分开领粥队伍")
    } else if city.clinic_weather_load(city.day) > 0 {
        Some("雨久棚地湿冷，可安排分棚、分时领粥")
    } else if city.plague >= 7.0 {
        Some("疫势已到七，可增设队列，减少领粥时的接触")
    } else {
        None
    }
}

impl Desk {
    pub fn needs_shelter_recheck(&self, city: &City) -> bool {
        self.visited != city.day && (city.flood > self.flood_seen
            || (city.sheltered > city.pop * 0.05 && city.sheltered > self.shelter_seen)
            || (city.clinic_weather_load(city.day) > 0 && city.day >= city.shelter_queues_until()))
    }

    pub fn observation(&self, task: Task) -> Option<&(u32, String)> {
        self.observations.get(task.observation_slot()?)?.as_ref()
    }

    pub fn unavailable(&self, task: Task, city: &City) -> Option<&'static str> {
        match task {
            Task::Survey(i) if self.surveyed[i] == city.day => return Some("这段今日已勘"),
            Task::Brace(i) if open_breach(city, i) => return Some("已是口门，请调河工堵口"),
            Task::Brace(i) if self.surveyed[i] != city.day => return Some("今日要先亲勘此段"),
            Task::Brace(i) if self.braced[i] == city.day => return Some("此段今日已护"),
            Task::Brace(i) if !needs_brace(city, i) => return Some("暂未见须抢护的险脚"),
            Task::CountGrain if self.counted == city.day => return Some("今日已点过仓"),
            Task::StoreGrain if self.counted != city.day => return Some("先清点仓粮"),
            Task::StoreGrain if self.reserve >= city.reserve_capacity() => return Some("高仓存满"),
            Task::StoreGrain if city.grain - RESERVE_LOAD < city.daily_grain_need() =>
                return Some("得留够今夜的口粮"),
            Task::OpenReserve if self.reserve <= 0.0 => return Some("高仓还没存粮"),
            Task::VisitShelter if self.visited == city.day => return Some("今日已问过棚户"),
            Task::ServePorridge if self.visited != city.day => return Some("先走访粥棚"),
            Task::ServePorridge if self.relieved == city.day => return Some("今日已添过急粥"),
            Task::ServePorridge if shelter_food_pressure(city).is_none() =>
                return Some("眼下未见须添急粥的信号"),
            Task::SplitQueue if self.visited != city.day => return Some("先走访粥棚"),
            Task::SplitQueue if self.separated == city.day => return Some("今日已经分棚"),
            Task::SplitQueue if shelter_queue_risk(city).is_none() =>
                return Some("眼下的积水与疫势尚无须分队"),
            _ => {}
        }
        let cost = task.cost();
        if city.silver < -cost.silver { Some("库银不足") }
        else if city.grain < -cost.grain { Some("仓粮不足") }
        else if city.labor < -cost.labor { Some("今日夫役不足") }
        else { None }
    }

    pub fn begin(&self, task: Task, city: &mut City) -> Result<(), &'static str> {
        if let Some(reason) = self.unavailable(task, city) { return Err(reason); }
        city.apply(&task.cost());
        Ok(())
    }

    pub fn finish(&mut self, task: Task, city: &mut City, time: u32) -> Msg {
        let (kind, report) = match task {
            Task::Survey(i) => {
                self.surveyed[i] = city.day;
                let bank = &city.sections[i];
                let headroom = bank.dike - city.pressure(i);
                let sign = if open_breach(city, i) { "这段已成口门" }
                    else if bank.hazard >= 0.50 { "出水带沙，堤脚有实险" }
                    else if bank.hazard >= 0.15 { "堤脚有渗痕，可先压护" }
                    else if needs_brace(city, i) { "未见暗漏，仍须防漫水或浸软" }
                    else { "未见渗痕，可先看别段" };
                let level = if headroom < 0.0 { format!("水势已高过此段堤顶 {:.2} 丈", -headroom) }
                    else { format!("离堤顶约 {:.2} 丈", headroom) };
                (if needs_brace(city, i) { Kind::Warn } else { Kind::Info },
                    format!("{}：{}。{}。勘验当时暗患等级：{}。", SEC_NAMES[i], sign, level, city.bank_hazard_grade(i)))
            }
            Task::Brace(i) => {
                self.braced[i] = city.day;
                if open_breach(city, i) {
                    (Kind::Warn, format!("{}动工时已经冲开。抢护料失了，须另调河工堵口。", SEC_NAMES[i]))
                } else {
                    let bank = &mut city.sections[i];
                    bank.hazard = (bank.hazard - 0.32).max(0.0);
                    bank.wet = (bank.wet - 6.0).max(0.0);
                    city.sync();
                    (Kind::Good, format!("{}的险脚压实了。渗水缓下来，堤顶高度照旧。", SEC_NAMES[i]))
                }
            }
            Task::CountGrain => {
                self.counted = city.day;
                let need = city.daily_grain_need();
                (Kind::Info, format!("主仓实存 {:.0} 石，今夜约需 {:.0} 石，另存高仓 {:.0} 石。", city.grain, need, self.reserve))
            }
            Task::StoreGrain => {
                self.reserve += RESERVE_LOAD;
                (Kind::Good, if city.livelihood_balance {
                    format!("三百石入了高仓，已存 {:.0}／{:.0} 石。主仓受淹时，高仓粮单独留存。",
                        self.reserve, city.reserve_capacity())
                } else { "三百石入了高仓。低处主仓受淹时，这笔单独留存。".into() })
            }
            Task::OpenReserve => {
                let grain = std::mem::take(&mut self.reserve);
                city.apply(&Delta { grain, ..Delta::ZERO });
                (Kind::Good, format!("高仓启封，{:.0} 石拨回主仓，可供取用。", grain))
            }
            Task::VisitShelter => {
                self.visited = city.day;
                self.shelter_seen = city.sheltered;
                self.flood_seen = city.flood;
                let food = shelter_food_pressure(city).unwrap_or("眼下未见须添急粥的信号");
                let queue = shelter_queue_risk(city).unwrap_or("眼下的积水与疫势尚无须分队");
                let clinic = if city.midseason_relief {
                    format!(" 病坊还有 {} 人待诊。", city.clinic_waiting)
                } else { String::new() };
                (Kind::Info, format!("供食：{food}。分队：{queue}。{clinic}"))
            }
            Task::ServePorridge => {
                self.relieved = city.day;
                city.record_porridge();
                city.apply(&Delta { morale: 2.0, ..Delta::ZERO });
                city.shift_fac("流民", 3.0);
                (Kind::Good, "赈棚添了一锅急粥，缓解眼下的供食压力。民心 +2，流民 +3。".into())
            }
            Task::SplitQueue => {
                self.separated = city.day;
                city.separate_shelter_queues();
                city.apply(&Delta { plague: -3.0, ..Delta::ZERO });
                let note = if city.midseason_relief { "领粥另设两处队列。疫势 −3，三夜内积水与拥挤带来的新增候诊人数约减半。" }
                    else if city.livelihood_watch { "领粥另设两处队列。疫势 −3，今夜起三夜减轻积水和拥挤造成的额外传播。" }
                    else { "领粥另设两处队列，减少接触。疫势 −3。" };
                (Kind::Good, note.into())
            }
        };
        self.notes[task.place() as usize] = Some((time, report.clone()));
        if let Some(slot) = task.observation_slot() {
            self.observations[slot] = Some((time, report.clone()));
        }
        Msg::new(kind, report)
    }
}
