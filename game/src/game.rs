//! 规则：一百天的雨、水、堤、粮、疫。

pub const DAYS: u32 = 100;

pub const SEC_NAMES: [&str; 4] = ["西堤", "北堤", "东堤", "南堤"];

/// 堤高上限。再往上，新土压不住旧土。
const RELIEF_INTERVAL: u32 = 12;
const FACTION_DRIFT: f64 = 0.007;
const TILT_GAP: f64 = 24.0;
const TILT_TRUST_LOSS: f64 = 0.08;
const FIRST_COALITION_NIGHT: u32 = 12;
const GRIEVANCE_WINDOW: u32 = 8;
const DRAFT_FARMER_LIMIT: f64 = 52.0;
const DRAFT_CREW_LIMIT: f64 = 58.0;

fn tilt_morale_loss(spread: f64) -> f64 {
    if spread >= TILT_GAP { (0.06 + (spread - TILT_GAP) * 0.010).min(0.32) } else { 0.0 }
}
pub const SHELTER_HEALTH_WARNING: f64 = 12.0;
pub const MARKET_WATCH_STOCK: f64 = 5.0;
pub const MARKET_EMPTY_STOCK: f64 = 0.75;
pub const CLINIC_WATCH_COUNT: u32 = 10;
pub const CLINIC_OVERLOAD_COUNT: u32 = 26;
pub const CLINIC_CAPACITY: u32 = 8;
pub const CLINIC_EXTRA_CARE: u32 = 32;

/// 一段堤：土质、浸透、隐患各自不同。
#[derive(Clone, Copy)]
pub struct Section {
    pub dike: f64,
    pub wet: f64,
    pub soil: f64,
    pub bias: f64,
    /// 隐藏的管涌、裂缝。巡堤才查得出。
    pub hazard: f64,
    /// 最近一次加筑的日子。新土未实，连着筑只会多藏患。
    pub built_day: u32,
}

/// 旧事未了：一个选择埋下的事，到日子才来收。
#[derive(Clone, Copy)]
pub struct Thread {
    pub id: &'static str,
    pub due: u32,
}

#[derive(Clone)]
pub struct Faction {
    pub name: &'static str,
    pub value: f64,
    /// 人情：他们欠你的，可讨还的次数。
    pub favor: i32,
    /// 旧怨：你欠他们的，攒到一定数目会来讨。
    pub grudge: i32,
}

/// 五方联手逼出来的期限。到期不答复，就按各自的手段拆台。
#[derive(Clone, Copy)]
pub struct Ultimatum {
    pub a: usize,
    pub b: usize,
    pub kind: u8,
    pub formed: u32,
    pub due: u32,
}

pub const FIELD_LEAVE_CREW: f64 = 12.0;
pub const LABOR_PETITION_MIN_CREW: f64 = 26.0;
pub const LABOR_PETITION_TRUST: f64 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaborReply {
    ReturnToFields,
    KeepCrews,
}

#[derive(Clone)]
pub struct Polity {
    pub ultimatum: Option<Ultimatum>,
    pub labor_reply: Option<LaborReply>,
    pub next_check: u32,
    /// 罢市到哪一日：商税锐减，米价上抬。
    pub market_closed: u32,
    /// 抗役到哪一日：加筑、浚河、开渠都出工不出力。
    pub work_slow: u32,
    /// 上一次逼宫的日子，免得两拨人日日来。
    pub last_coalition: u32,
    /// 下一次「势力倾轧」可发生的日子。强的一方欺压弱的一方，会自己找上门。
    pub power_due: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Info,
    Good,
    Bad,
    Warn,
    Big,
}

pub struct Msg {
    pub text: String,
    pub kind: Kind,
    pub bulletin: Option<(Bulletin, &'static str)>,
    pub posting: Option<crate::accounts::Posting>,
}

#[derive(Clone, Copy)]
pub enum Bulletin { River, Boat, Relief, Grain, Health, Papers, Market, Field }

impl Msg {
    pub fn new(kind: Kind, text: impl Into<String>) -> Msg {
        Msg { text: text.into(), kind, bulletin: None, posting: None }
    }

    pub fn bulletin(mut self, subject: Bulletin, title: &'static str) -> Self {
        self.bulletin = Some((subject, title));
        self
    }

    pub fn accounts(mut self, title: &'static str, silver: f64, grain: f64, unusual: bool) -> Self {
        self.posting = Some(crate::accounts::Posting {
            title, funds: crate::accounts::Funds { silver, grain, reserve: 0.0 }, unusual,
        });
        self
    }
}

/// 一次选择带来的增减。pop_pct 是人口百分比，pop_n 是人。
#[derive(Clone, Copy, Default)]
pub struct Delta {
    pub silver: f64,
    pub grain: f64,
    pub morale: f64,
    pub court: f64,
    pub pop_pct: f64,
    pub pop_n: f64,
    pub departures: f64,
    pub dike: f64,
    pub water: f64,
    pub plague: f64,
    pub wet: f64,
    pub labor: f64,
    /// 米价的直接增减（两/石），由事件与政令拨动市面。
    pub price: f64,
}

impl Delta {
    pub const ZERO: Delta = Delta {
        silver: 0.0,
        grain: 0.0,
        morale: 0.0,
        court: 0.0,
        pop_pct: 0.0,
        pop_n: 0.0,
        departures: 0.0,
        dike: 0.0,
        water: 0.0,
        plague: 0.0,
        wet: 0.0,
        labor: 0.0,
        price: 0.0,
    };
}

#[derive(Clone)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed | 1)
    }

    pub fn state(&self) -> u32 { self.0 }
    pub fn next_f(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f64) / (u32::MAX as f64)
    }
    pub fn chance(&mut self, p: f64) -> bool {
        self.next_f() < p
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next_f()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BankRisk {
    Low,
    Medium,
    High,
    Open,
}

impl BankRisk {
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "低",
            Self::Medium => "中",
            Self::High => "高",
            Self::Open => "口门未合",
        }
    }
}

#[derive(Clone)]
pub struct City {
    revised_balance: bool,
    pub river_relief_balance: bool,
    pub livelihood_balance: bool,
    pub labor_petitions: bool,
    pub livelihood_watch: bool,
    pub midseason_relief: bool,
    pub clinic_pressure_enabled: bool,
    pub civic_pressure: bool,
    pub scenario_porridge: bool,
    pub precise_story_records: bool,
    pub market_stock: f64,
    pub market_shortage_nights: u32,
    market_rise_reported: bool,
    market_crowd_reported: bool,
    pub clinic_waiting: u32,
    pub clinic_new: u32,
    pub clinic_seen: u32,
    pub clinic_last: String,
    pub plague_last: String,
    pub dike_wear_last: Option<[f64; 4]>,
    pub clinic_overload_nights: u32,
    clinic_overload_reported: bool,
    queues_orderly_until: u32,
    market_warning_active: bool,
    shelter_warning_active: bool,
    pub day: u32,
    pub ap: u32,
    pub pop: f64,
    pub pop0: f64,
    pub grain: f64,
    pub silver: f64,
    pub morale: f64,
    pub labor: f64,
    pub dike: f64,
    pub water: f64,
    pub rain: f64,
    /// 最湿一段的浸透，供界面显示。
    pub wet: f64,
    pub sections: [Section; 4],
    pub factions: [Faction; 5],
    pub price: f64,
    pub forecast: [f64; 3],
    pub report: u32,
    /// 今日上游洪峰：几时到、涨几丈。塘报能提前把时辰送到案头。
    pub crests: Vec<(u32, f64)>,
    /// 上游流域积潦：连日大雨后，洪峰会比常年更凶。
    pub basin: f64,
    pub plague: f64,
    pub dead: f64,
    pub departed: f64,
    pub sheltered: f64,
    pub breach: u32,
    pub breach_sec: usize,
    pub flood: f64,
    pub bundles: u8,
    pub mouth: u8, // 0敞口、1挂缆、2验漏、3压成
    pub evacuated: bool,
    pub strategy: u8,
    /// 祭河之后，河工守夜的劲头还能撑几日。
    pub bless: u32,
    /// 老杜拿到撤班线之后的三日：堤上人心稳，隐患长得慢。
    pub standdown: u32,
    pub canal: bool,
    /// 0 = 故道；1 = 新河贴着城下走。
    pub river_shift: f64,
    pub river_decided: bool,
    pub inner_only: bool,
    pub opened_city: bool,
    pub closed_city: bool,
    pub admission_closed_until: u32,
    pub south_gate_sealed: bool,
    pub broke_east: bool,
    /// 朝誉：御史考成、朝廷观感。可换粮换银，也会要你的官。
    pub court: f64,
    /// 下次御史巡河之日。
    pub audit_day: u32,
    /// 本日是否已报过「距堤顶只剩几尺」，免得同一日反复惊扰。
    pub margin_warn: u32,
    /// 曾向御史粉饰安澜，到日若决口便要清算。
    pub cover_up: bool,
    pub cover_due: u32,
    /// 曾厚馈程仪，九日后东窗事发。
    pub bribe: bool,
    /// 报灾请赈的冷静期。
    pub relief_day: u32,
    /// 祥符支线：是否实地复勘别名与未报低地。
    pub xiangfu_checked: bool,
    /// 已核实两联票并补录迁居后的灾户住处。
    pub relief_reconciled: bool,
    /// 旧事重演的间隔：可反复的政令，旧事不该日日来讨。
    pub cd: Vec<(&'static str, u32)>,
    /// 旧事未了：由选择埋下，日后由事件来收。
    pub threads: Vec<Thread>,
    /// 最近一次五方堂议的日子。
    pub court_last: u32,
    /// 五方联手、罢市与抗役。
    pub polity: Polity,
    /// 邻县：陈留、封丘、中牟，各有关系与来信。
    pub neighbors: crate::neighbors::Neighbors,
    /// 已演过的三方倾轧：士绅压流民、商贾压农户、河工压士绅。
    pub power_done: [bool; 3],
    /// 最近一次平粜、征夫、煮粥、劝分的日子；五方据此判断你站哪边。
    pub last_granary: u32,
    pub last_inspect: u32,
    pub last_conscript: u32,
    pub last_porridge: u32,
    pub sold_count: u32,
    pub draft_count: u32,
    pub levy_count: u32,
    /// 各方的「人情日」与「积怨日」，用来判断同盟里谁先被私下安抚。
    pub gift_day: [u32; 5],
    pub grievance_day: [u32; 5],
    pub ending: Option<Ending>,
    pub rng: Rng,
}

#[derive(Clone)]
pub struct Ending {
    pub title: String,
    pub rank: String,
    pub tale: String,
    pub win: bool,
}

impl City {
    pub fn new(seed: u32) -> City {
        Self::with_balance(seed, true)
    }

    pub fn with_balance(seed: u32, revised_balance: bool) -> City {
        let mut c = City {
            revised_balance,
            river_relief_balance: revised_balance,
            livelihood_balance: revised_balance,
            labor_petitions: revised_balance,
            livelihood_watch: revised_balance,
            midseason_relief: revised_balance,
            clinic_pressure_enabled: revised_balance,
            civic_pressure: revised_balance,
            scenario_porridge: revised_balance,
            precise_story_records: revised_balance,
            market_stock: 10.0,
            market_shortage_nights: 0,
            market_rise_reported: false,
            market_crowd_reported: false,
            clinic_waiting: 0,
            clinic_new: 0,
            clinic_seen: 0,
            clinic_last: String::new(),
            plague_last: String::new(),
            dike_wear_last: None,
            clinic_overload_nights: 0,
            clinic_overload_reported: false,
            queues_orderly_until: 0,
            market_warning_active: false,
            shelter_warning_active: false,
            day: 1,
            ap: 2,
            pop: 48000.0,
            pop0: 48000.0,
            grain: 32000.0,
            silver: 6000.0,
            morale: 62.0,
            labor: 40.0,
            dike: 5.0,
            water: 3.95,
            rain: 0.45,
            wet: 12.0,
            sections: [
                Section { dike: 5.20, wet: 10.0, soil: 1.00, bias: 0.15, hazard: 0.0, built_day: 0 },
                Section { dike: 4.90, wet: 12.0, soil: 1.05, bias: 0.05, hazard: 0.0, built_day: 0 },
                Section { dike: 4.50, wet: 16.0, soil: 1.20, bias: -0.10, hazard: 0.0, built_day: 0 },
                Section { dike: 4.70, wet: 8.0, soil: 1.10, bias: 0.00, hazard: 0.0, built_day: 0 },
            ],
            factions: [
                Faction { name: "士绅", value: 55.0, favor: 1, grudge: 0 },
                Faction { name: "农户", value: 60.0, favor: 1, grudge: 0 },
                Faction { name: "商贾", value: 58.0, favor: 1, grudge: 0 },
                Faction { name: "流民", value: 45.0, favor: 0, grudge: 0 },
                Faction { name: "河工", value: 52.0, favor: 1, grudge: 0 },
            ],
            price: 0.34,
            forecast: [0.55, 0.60, 0.62],
            report: 0,
            crests: Vec::new(),
            basin: 0.0,
            plague: 4.0,
            dead: 0.0,
            departed: 0.0,
            sheltered: 0.0,
            breach: 0,
            breach_sec: 0,
            flood: 0.0,
            bundles: 3,
            mouth: 0,
            evacuated: false,
            strategy: 0,
            bless: 0,
            standdown: 0,
            canal: false,
            river_shift: 0.0,
            river_decided: false,
            inner_only: false,
            opened_city: false,
            closed_city: false,
            admission_closed_until: 0,
            south_gate_sealed: false,
            broke_east: false,
            court: 58.0,
            audit_day: 20,
            margin_warn: 0,
            cover_up: false,
            cover_due: 0,
            bribe: false,
            relief_day: 0,
            xiangfu_checked: false,
            relief_reconciled: false,
            cd: Vec::new(),
            threads: Vec::new(),
            court_last: 0,
            neighbors: crate::neighbors::Neighbors::new(),
            polity: Polity {
                ultimatum: None,
                labor_reply: None,
                next_check: 10,
                market_closed: 0,
                work_slow: 0,
                last_coalition: 0,
                power_due: 12,
            },
            power_done: [false; 3],
            last_granary: 0,
            last_inspect: 0,
            last_conscript: 0,
            last_porridge: 0,
            sold_count: 0,
            draft_count: 0,
            levy_count: 0,
            gift_day: [0; 5],
            grievance_day: [0; 5],
            ending: None,
            rng: Rng::new(seed),
        };
        c.sync();
        c.begin_day();
        c
    }

    pub fn sync(&mut self) {
        self.dike = self.sections.iter().map(|s| s.dike).fold(f64::MAX, f64::min);
        self.wet = self.sections.iter().map(|s| s.wet).fold(0.0, f64::max);
    }

    /// 最低的一段。
    pub fn weakest(&self) -> usize {
        let mut k = 0;
        for i in 1..4 {
            if self.sections[i].dike < self.sections[k].dike {
                k = i;
            }
        }
        k
    }

    pub fn pressure(&self, i: usize) -> f64 {
        // 隐患不是栏上的一个小数：管涌、裂缝会把整段堤的挡水能力一起拖下去。
        self.water + self.sections[i].bias + self.sections[i].hazard * 0.45
    }

    pub fn bank_clearance(&self, i: usize) -> f64 {
        self.sections[i].dike - self.pressure(i)
    }

    /// 眼下这一时辰水会涨多少（丈）。只看本地雨势与改道后的急流，不含未报的水头。
    pub fn hourly_rise(&self) -> f64 {
        // 河身上游来水不断，哪怕本地雨歇，水也还在慢慢涨；连日大雨再额外添一截。
        let steep = if self.river_shift > 0.4 { 0.012 } else { 0.0 };
        ((self.local_rain_rise() + (self.rain - 0.55).max(0.0) * 0.17 + steep) / 24.0).max(0.0)
    }

    pub fn dike_cap(&self) -> f64 { if self.revised_balance { 10.6 } else { 9.2 } }

    fn local_rain_rise(&self) -> f64 { if self.revised_balance { 0.014 } else { 0.033 } }

    fn crest_scale(&self) -> f64 { if self.revised_balance { 0.65 } else { 1.0 } }

    pub fn critical_bank(&self) -> usize {
        (0..self.sections.len()).min_by(|&a, &b| {
            self.bank_clearance(a).total_cmp(&self.bank_clearance(b))
        }).unwrap_or(0)
    }

    /// 五方里最强与最弱，中间隔着多远。
    pub fn power_rank(&self) -> (usize, usize, f64) {
        let mut top = 0;
        let mut low = 0;
        for i in 1..self.factions.len() {
            if self.factions[i].value > self.factions[top].value { top = i; }
            if self.factions[i].value < self.factions[low].value { low = i; }
        }
        (top, low, self.factions[top].value - self.factions[low].value)
    }

    pub fn projected_tilt(&self) -> (usize, usize, f64, f64, f64) {
        let (top, low, spread) = self.power_rank();
        let night_spread = spread * (1.0 - FACTION_DRIFT);
        let loss = tilt_morale_loss(night_spread);
        let trust_loss = if loss > 0.0 { TILT_TRUST_LOSS } else { 0.0 };
        (top, low, night_spread, loss, trust_loss)
    }

    /// 眼下真正会生事的一对：强的一方压着弱的一方，且这一对还没演过。
    /// 城栏的「势倾」与夜里找上门的倾轧事件，都从这一处取，免得说的和做的不是一对。
    pub fn power_pair(&self) -> Option<(usize, usize, f64)> {
        const PAIRS: [(usize, usize); 3] = [(0, 3), (2, 1), (4, 0)];
        let mut best: Option<(usize, usize, f64)> = None;
        for (k, (s, w)) in PAIRS.iter().enumerate() {
            if self.power_done[k] { continue; }
            let sv = self.factions[*s].value;
            let wv = self.factions[*w].value;
            if sv >= 62.0 && wv <= 45.0 && sv - wv >= 20.0 {
                let gap = sv - wv;
                if best.map_or(true, |(_, _, g)| gap > g) { best = Some((*s, *w, gap)); }
            }
        }
        best
    }

    pub fn strategy_name(&self) -> &'static str {
        match self.strategy {
            1 => "徙民让水",
            2 => "开渠分洪",
            3 => "缮完故堤",
            _ => "未定",
        }
    }

    /// 方略不是结局里的一句话：它在工价、成效与伤亡上各有一处实证。
    pub fn strategy_note(&self) -> &'static str {
        match self.strategy {
            1 if self.revised_balance => "决口时额外减轻一成半伤亡。日后增筑基价由 115 两升至 136 两。",
            1 => "决口时额外减轻一成半伤亡。日后增筑基价由 130 两升至 154 两。",
            2 => "日后开渠基价由 380 两降至 320 两，退水更多。分出去的水会淹田，推高米价。",
            3 => "同等工况下，加筑成效多两成，新土新增的隐患减半。旧堤损耗也慢一些。",
            _ => "县里暂按常例办差。查过堤情和钱粮后，可再议备汛方略。",
        }
    }

    pub fn angry(&self) -> &Faction {
        let mut k = 0;
        for i in 1..self.factions.len() {
            if self.factions[i].value < self.factions[k].value {
                k = i;
            }
        }
        &self.factions[k]
    }

    pub fn shift_fac(&mut self, name: &str, d: f64) {
        for i in 0..self.factions.len() {
            if self.factions[i].name == name {
                self.factions[i].value = (self.factions[i].value + d).clamp(0.0, 100.0);
                if d >= 4.0 {
                    self.gift_day[i] = self.day;
                } else if d <= -4.0 {
                    self.grievance_day[i] = self.day;
                }
            }
        }
    }

    pub fn fac(&self, name: &str) -> f64 {
        self.factions
            .iter()
            .find(|f| f.name == name)
            .map(|f| f.value)
            .unwrap_or(50.0)
    }

    /// 一次大的人情往来：欠你的记一笔，被你伤了也记一笔。
    pub fn remember(&mut self, name: &str, d: f64) {
        for f in self.factions.iter_mut() {
            if f.name == name {
                if d >= 6.0 {
                    f.favor = (f.favor + 1).min(3);
                } else if d <= -6.0 {
                    f.grudge = (f.grudge + 1).min(3);
                }
            }
        }
    }

    pub fn favor_of(&self, name: &str) -> i32 {
        self.factions.iter().find(|f| f.name == name).map(|f| f.favor).unwrap_or(0)
    }

    pub fn grudge_of(&self, name: &str) -> i32 {
        self.factions.iter().find(|f| f.name == name).map(|f| f.grudge).unwrap_or(0)
    }

    /// 讨还一份人情：立时见效，但对方心里会记一笔。
    pub fn call_favor(&mut self, name: &str) -> Result<Msg, &'static str> {
        let mut hit = false;
        for f in self.factions.iter_mut() {
            if f.name == name {
                if f.favor <= 0 {
                    return Err("这一方的人情已经用完了。");
                }
                f.favor -= 1;
                f.value = (f.value - 3.0).clamp(0.0, 100.0);
                hit = true;
            }
        }
        if !hit {
            return Err("城中没有这一方。");
        }
        let m = match name {
            "士绅" => {
                self.grain += 1200.0;
                self.mark("ev_favor_debt", 10);
                Msg::new(Kind::Good, "沈敬之开了私仓，先借一千二百石：『秋后连本带息，大人莫忘了。』")
            }
            "商贾" => {
                self.silver += 450.0;
                self.mark("ev_favor_debt", 10);
                Msg::new(Kind::Good, "钱掌柜把一包碎银推过柜台：『先拿去支应，船脚钱照旧算。』")
            }
            "农户" => {
                self.labor += 35.0;
                Msg::new(Kind::Good, "王里正回村敲了锣，三十五名丁壮扛着锹上了堤。")
            }
            "流民" => {
                self.report = 3;
                self.refresh_forecast();
                Msg::new(Kind::Good, "周三从城外回来，一路问了七个渡口：『后三日的水，我敢打包票。』")
            }
            "河工" => {
                for s in self.sections.iter_mut() {
                    s.wet = (s.wet - 18.0).max(0.0);
                }
                let k = self.weakest();
                self.sections[k].dike = (self.sections[k].dike + 0.15).min(self.dike_cap());
                self.sync();
                Msg::new(Kind::Good, "老杜把人分成两班，连夜把最薄的一段重新压了一遍。")
            }
            _ => Msg::new(Kind::Info, "人情记在账上。"),
        };
        Ok(m)
    }

    /// 埋下一件旧事，delay 日后由事件来收。同一件事只记一次。
    pub fn mark(&mut self, id: &'static str, delay: u32) {
        if self.threads.iter().any(|t| t.id == id) {
            return;
        }
        if self.cd.iter().any(|(k, d)| *k == id && self.day < *d) {
            return;
        }
        let due = self.day + delay;
        self.threads.push(Thread { id, due });
    }

    /// 新的一天开始：报天气、给行动点与夫役。
    pub fn begin_day(&mut self) {
        self.ap = 3;
        self.margin_warn = 0;
        self.labor = (34.0 + self.pop / self.pop0 * 14.0 + self.morale * 0.12).round();
        let mut r = rain_curve(self.day);
        if self.rng.chance(0.14) {
            r = (r + self.rng.range(0.12, 0.26)).min(1.0);
        }
        self.rain = r;
        self.refresh_forecast();
        // 上游流域先攒雨，再放水。连日落雨之后，同一场洪峰会比常年高出一截。
        self.basin = (self.basin * 0.94 + (self.rain - 0.50).max(0.0) * 1.2).min(20.0);
        // 洪峰按日先定下时辰。没有塘报，它只是某时忽然陡涨；
        // 有塘报，玩家能提前把工、料和人手挪开。
        self.crests = crest_plan(self.day, self.basin, self.crest_scale(), &mut self.rng);
        // 新出的堤身隐患，未必有人看见。
        if self.rng.chance(0.22) {
            let i = ((self.rng.next_f() * 4.0) as usize).min(3);
            if self.sections[i].hazard < 0.2 {
                self.sections[i].hazard = self.rng.range(0.45, 1.0);
            }
        }
    }

    fn refresh_forecast(&mut self) {
        let noise = if self.report > 0 { 0.025 } else { 0.13 };
        for k in 0..3 {
            let base = rain_curve(self.day + k as u32 + 1);
            self.forecast[k] = (base + self.rng.range(-noise, noise)).clamp(0.15, 1.0);
        }
    }

    pub fn fresh_report(&mut self) {
        self.report=3;
        self.refresh_forecast();
    }

    pub fn rain_text(&self) -> &'static str {
        match self.rain {
            r if r >= 0.92 => "倾盆",
            r if r >= 0.80 => "暴雨",
            r if r >= 0.66 => "大雨",
            r if r >= 0.52 => "中雨",
            r if r >= 0.38 => "细雨",
            _ => "微雨",
        }
    }

    /// 志桩走一格：本地雨逐时入河，两个上游来水脉冲有前后。
    pub fn water_hour(&mut self, hour: u32) -> Option<(Msg, bool)> {
        let surge: f64 = self.crests.iter().filter(|(h, _)| *h == hour).map(|(_, r)| *r).sum();
        let rise = self.hourly_rise();
        self.water = (self.water + rise + surge).clamp(0.6, 10.0);
        let margin = self.bank_clearance(self.critical_bank());
        if surge > 0.0 {
            let close = if margin < 0.9 {
                format!("{}距堤顶只剩{:.1}尺。", SEC_NAMES[self.critical_bank()], margin.max(0.0) * 10.0)
            } else {
                String::new()
            };
            return Some((Msg::new(Kind::Warn,
                format!("{}洪峰到了，志桩一炷香陡涨{}寸。{}", flood_name(self.day), (surge*100.0).round(), close)), true));
        }
        // 塘报在手：上游水头提前一日、临到前一时辰各报一次。
        if self.report > 0 {
            if hour == 1 && !self.crests.is_empty() {
                let when = self.crests.iter().map(|(h, _)| format!("{}时", h)).collect::<Vec<_>>().join("、");
                let total: f64 = self.crests.iter().map(|(_, r)| r).sum();
                return Some((Msg::new(Kind::Info, format!(
                    "塘报：今日{}有{}洪峰，共约涨{}寸。堤上要动的工，趁早安排。",
                    when, flood_name(self.day), (total * 100.0).round()
                )), false));
            }
            let next: f64 = self.crests.iter().filter(|(h, _)| *h == hour + 1).map(|(_, r)| *r).sum();
            if next > 0.0 {
                return Some((Msg::new(Kind::Warn, format!(
                    "塘报递到：上游水头约{}时到，涨{}寸。堵口的、巡堤的，都得赶在这之前。", hour + 1, (next * 100.0).round()
                )), false));
            }
        }
        if margin < 0.55 && self.margin_warn != self.day {
            self.margin_warn = self.day;
            return Some((Msg::new(Kind::Bad, format!(
                "堤上急报：{}只剩{:.1}尺。水还在涨，再有几个时辰就要漫顶。",
                SEC_NAMES[self.critical_bank()],
                margin.max(0.0) * 10.0
            )), true));
        }
        None
    }

    pub fn reserve_capacity(&self) -> f64 {
        if self.livelihood_balance { 1800.0 } else { 600.0 }
    }

    pub fn plague_market_threshold(&self) -> f64 {
        if self.livelihood_balance { 55.0 } else { 60.0 }
    }

    pub fn daily_grain_need(&self) -> f64 {
        self.pop * 0.0064
    }

    pub fn indemnity_buys_rice(&self) -> bool {
        self.price < 0.65 && self.flood <= 0.0
            && (!self.precise_story_records || !self.midseason_relief || self.market_stock > MARKET_EMPTY_STOCK)
    }

    pub fn open_admissions(&mut self) {
        self.opened_city = true;
        self.admission_closed_until = 0;
    }

    pub fn close_admissions(&mut self, days: u32) {
        self.closed_city = true;
        self.admission_closed_until = self.day + days;
    }

    pub fn take_departures(&mut self, people: f64) {
        let leaving = people.clamp(0.0, self.pop);
        self.pop -= leaving;
        self.departed += leaving;
        self.sheltered = self.sheltered.min(self.pop);
    }

    pub fn record_porridge(&mut self) {
        self.last_porridge = self.day;
    }

    pub fn separate_shelter_queues(&mut self) {
        self.queues_orderly_until = self.day + 3;
    }

    pub fn shelter_is_crowded(&self) -> bool {
        self.sheltered > self.pop * 0.05
    }

    pub fn porridge_relief_active(&self) -> bool {
        self.last_porridge > 0 && self.day < self.last_porridge + 3
    }

    pub fn porridge_relief_ends(&self) -> u32 {
        if self.last_porridge == 0 { 0 } else { self.last_porridge + 3 }
    }

    fn livelihood_rain(&self, day: u32) -> f64 {
        if day <= self.day { self.rain }
        else { self.forecast.get((day - self.day - 1) as usize).copied().unwrap_or_else(|| rain_curve(day)) }
    }

    pub(crate) fn market_supply_terms(&self, day: u32, flooded: bool) -> (f64, &'static str, f64) {
        if day < 17 { return (0.0, "尚未起算逐夜到货", 0.0); }
        if day < self.polity.market_closed { return (-2.1, "粮行罢市", 0.0); }
        if flooded { return (-1.8, "街市积水", 0.0); }
        if !self.civic_pressure {
            return if self.basin >= 1.65 && self.rain >= 0.61 { (-1.45, "连雨阻航", 0.0) }
                else { (0.95, "粮路正常", 0.0) };
        }
        let trust = self.fac("商贾");
        let blocked = self.basin >= 1.25 && self.livelihood_rain(day) >= 0.64;
        let hauling = if trust < 42.0 { -0.40 } else if (62.0..=78.0).contains(&trust) { 0.48 } else { 0.0 };
        if blocked { (-1.02, "连雨阻航", hauling) } else { (1.0, "粮路正常", hauling) }
    }

    pub fn market_night_price(&self, mut price: f64, stock: f64, day: u32, flooded: bool) -> f64 {
        let squeeze = (1.0 - stock / MARKET_WATCH_STOCK).clamp(0.0, 1.0);
        if stock <= MARKET_WATCH_STOCK {
            let scarcity_price = if self.civic_pressure { 0.49 + 0.20 * squeeze } else { 0.38 + 0.19 * squeeze };
            price += (scarcity_price - price).max(0.0) * 0.28 * squeeze;
        } else if stock >= 7.0 {
            price -= (price - 0.46).max(0.0) * 0.07;
        }
        let drift = 0.002 + (0.007 * squeeze) + if flooded { 0.006 } else { 0.0 };
        price = (price * (1.0 + drift)).clamp(0.22, 1.4);
        self.market_price_modifiers(price, day)
    }

    pub fn market_hardship(&self, price: f64, stock: f64) -> f64 {
        let unaffordable = ((price - 0.46) / 0.24).max(0.0);
        let scarcity = ((3.0 - stock) / 3.0).max(0.0);
        let base = (unaffordable + 0.55 * scarcity).min(1.0);
        let extreme_price = if self.livelihood_balance {
            0.25 * ((price - 0.70) / 0.20).clamp(0.0, 1.0)
        } else { 0.0 };
        base + extreme_price
    }

    pub fn merchant_delivery(stock: f64, price: f64) -> (f64, f64) {
        ((stock + 3.5).min(10.0), (price * 0.94).max(0.22))
    }

    pub fn market_crowd_reported(&self) -> bool { self.market_crowd_reported }

    pub fn market_crowd_conditions(nights: u32, price: f64, fed: bool) -> bool {
        nights >= 3 && price >= 0.51 && !fed
    }

    fn market_price_modifiers(&self, price: f64, day: u32) -> f64 {
        if day < self.polity.market_closed { (price * 1.012).min(1.4) } else { price }
    }

    fn settle_market_supply(&mut self, need: f64, notices: &mut Vec<Msg>) {
        let flooded = self.flood > 0.0;
        let before = self.market_stock;
        let (base, reason, hauling) = self.market_supply_terms(self.day, flooded);
        self.market_stock = (before + (base + hauling)).clamp(0.0, 10.0);
        let hauling = if hauling != 0.0 { format!("，粮行配合项 {hauling:+.2} 日") } else { String::new() };
        let flow = format!("本夜市粮周转从 {before:.1} 日到 {:.1} 日。{reason} {base:+.2} 日{hauling}。", self.market_stock);
        if self.market_stock <= MARKET_EMPTY_STOCK {
            self.market_shortage_nights += 1;
            if self.market_shortage_nights == 1 {
                notices.push(Msg::new(Kind::Warn, format!("{flow}有铺子卖空。主仓是另一笔账。有余粮可平粜，买不起的先安排赈粥。"))
                    .bulletin(Bulletin::Market, "市粮断供"));
            }
        } else {
            self.market_shortage_nights = 0;
            if self.market_stock >= 4.5 { self.market_crowd_reported = false; }
        }
        if !self.market_warning_active && self.market_stock <= MARKET_WATCH_STOCK {
            self.market_warning_active = true;
            notices.push(Msg::new(Kind::Warn, format!("{flow}主仓约够 {:.0} 夜。先看买粮船期；若主仓有余，可以预备平粜。",
                self.grain / need.max(1.0))).bulletin(Bulletin::Market, "粮价预警"));
        } else if self.market_stock >= 7.0 {
            self.market_warning_active = false;
            self.market_rise_reported = false;
        }
        self.price = self.market_night_price(self.price, self.market_stock, self.day, flooded);
    }

    fn report_market_price(&mut self, notices: &mut Vec<Msg>) {
        if self.market_warning_active && self.market_stock <= 3.5 && self.price >= 0.46 && !self.market_rise_reported {
            self.market_rise_reported = true;
            notices.push(Msg::new(Kind::Warn, format!("市场到粮仍不足，今夜每石 {:.2} 两。平粜能把官粮送进市面并压价。赈粥能解饥，但店里可卖的粮还得补。{}", self.price, if self.civic_pressure { "贵米和缺货还会拖低商税。" } else { "" }))
                .bulletin(Bulletin::Market, "米价转涨"));
        }
        if Self::market_crowd_conditions(self.market_shortage_nights, self.price, self.porridge_relief_active())
            && !self.market_crowd_reported
        {
            self.market_crowd_reported = true;
            self.morale = (self.morale - 2.0).max(0.0);
            self.shift_fac("流民", -2.0);
            notices.push(Msg::new(Kind::Bad, format!("有粮铺连着三夜没补足，米价已到 {:.2} 两。排队的人围住了粮行：今日的米买不到，棚里也还没得粥。可先赈粥稳住等粮人，再查主仓和运粮船期。民心 −2，流民信任 −2。", self.price))
                .bulletin(Bulletin::Market, "米行聚众"));
        }
    }

    pub fn clinic_conditions(&self, flooded: bool, short_rations: bool) -> Vec<&'static str> {
        let mut reasons = Vec::new();
        if self.clinic_weather_load(self.day) > 0 { reasons.push("连雨使棚地湿冷"); }
        if self.civic_pressure && self.market_hardship(self.price, self.market_stock) >= 0.65
            && !self.porridge_relief_active() { reasons.push("买不起米的病家增多"); }
        if flooded { reasons.push("街巷积水"); }
        if self.shelter_is_crowded() { reasons.push("高地安置超过全城人口的 5%"); }
        if self.opened_city && !self.inner_only { reasons.push("城门在接纳灾户"); }
        if short_rations { reasons.push("当夜口粮不足"); }
        if self.plague >= 12.0 { reasons.push("原有疫势偏高"); }
        reasons
    }

    pub fn clinic_weather_load(&self, day: u32) -> u32 {
        if !self.civic_pressure || day < 17 || self.basin < 1.05 { return 0; }
        let rain = self.livelihood_rain(day);
        if rain >= 0.70 { 10 } else if rain >= 0.65 { 7 } else { 0 }
    }

    pub fn clinic_crew_loss(&self, waiting: u32) -> f64 {
        if !self.civic_pressure || waiting < 18 { 0.0 }
        else { (4 + (waiting - 18) / 5).min(12) as f64 }
    }

    fn clinic_inputs(&self, day: u32, plague: f64, flooded: bool, short_rations: bool, staple_stress: bool)
        -> ([(&'static str, u32); 3], [(&'static str, u32); 4])
    {
        let shelter_intake = if self.shelter_is_crowded() {
            (self.sheltered / 480.0).ceil().clamp(6.0, 13.0) as u32
        } else { 0 };
        ([
            ("街巷积水", if flooded { 12 } else { 0 }),
            ("高地安置拥挤", shelter_intake),
            ("连雨棚地湿冷", self.clinic_weather_load(day)),
        ], [
            ("接纳灾户", if self.opened_city && !self.inner_only { 4 } else { 0 }),
            ("当夜口粮不足", if short_rations { 8 } else { 0 }),
            ("米贵缺货", if !short_rations && staple_stress { 3 } else { 0 }),
            ("已有疫势", ((plague - 8.0).max(0.0) / 4.0).floor() as u32),
        ])
    }

    fn clinic_intake_total(preventable: &[(&str, u32)], other: &[(&str, u32)], orderly: bool) -> u32 {
        let subtotal: u32 = preventable.iter().map(|(_, count)| count).sum();
        2 + subtotal / if orderly { 2 } else { 1 } + other.iter().map(|(_, count)| count).sum::<u32>()
    }

    pub fn clinic_night_intake(&self, day: u32, plague: f64, flooded: bool, short_rations: bool, orderly: bool, staple_stress: bool) -> u32 {
        let (preventable, other) = self.clinic_inputs(day, plague, flooded, short_rations, staple_stress);
        Self::clinic_intake_total(&preventable, &other, orderly)
    }

    pub fn shelter_queues_until(&self) -> u32 { self.queues_orderly_until }

    pub fn clinic_pressure(waiting: u32, nights: u32) -> f64 {
        if nights < 2 { 0.0 }
        else { (0.18 + f64::from(waiting.saturating_sub(CLINIC_OVERLOAD_COUNT)) * 0.009).min(0.75) }
    }

    fn plague_night_terms(&self, day: u32, flooded: bool, starving: bool, orderly: bool)
        -> [(&'static str, f64); 8]
    {
        let refuge = self.fac("流民");
        let crowded = self.shelter_is_crowded();
        [
            ("平常出入与自缓", 0.16 - 0.45),
            ("棚户配合", if refuge < 28.0 { 0.35 } else if refuge > 60.0 { -0.20 } else { 0.0 }),
            ("街巷积水", if flooded { 1.1 } else { 0.0 }),
            ("当夜口粮不足", if starving { 0.8 } else { 0.0 }),
            ("开门接纳灾户", if self.opened_city && !self.inner_only { 0.30 } else { 0.0 }),
            ("高地安置拥挤", if crowded { 0.25 } else { 0.0 }),
            ("积水或拥挤且未分棚", if self.livelihood_watch && day >= 24 && (crowded || flooded) && !orderly {
                if flooded { 0.65 } else { 0.40 }
            } else { 0.0 }),
            ("退守内城", if self.inner_only { 0.45 } else { 0.0 }),
        ]
    }

    pub fn plague_night_change(&self, day: u32, flooded: bool, starving: bool, orderly: bool) -> f64 {
        self.plague_night_terms(day, flooded, starving, orderly).iter().map(|&(_, change)| change).sum()
    }

    fn settle_clinic(&mut self, flooded: bool, short_rations: bool, notices: &mut Vec<Msg>) {
        let orderly = self.day < self.queues_orderly_until;
        let staple_stress = self.civic_pressure && !self.porridge_relief_active()
            && self.market_hardship(self.price, self.market_stock) >= 0.65;
        let previous = self.clinic_waiting;
        let (preventable, other) = self.clinic_inputs(self.day, self.plague, flooded, short_rations, staple_stress);
        self.clinic_new = Self::clinic_intake_total(&preventable, &other, orderly);
        self.clinic_waiting += self.clinic_new;
        self.clinic_seen = self.clinic_waiting.min(CLINIC_CAPACITY);
        self.clinic_waiting -= self.clinic_seen;
        let parts = preventable.iter().chain(&other).filter(|(_, count)| *count > 0)
            .map(|(why, count)| format!("{why} +{count} 人")).collect::<Vec<_>>();
        let subtotal: u32 = preventable.iter().map(|(_, count)| count).sum();
        let partition = if orderly && subtotal > 0 {
            format!("。分棚把积水、拥挤和湿冷三项合计从 {subtotal} 人减到 {} 人", subtotal / 2)
        } else { String::new() };
        let factors = if parts.is_empty() { String::new() } else { format!("、{}", parts.join("、")) };
        self.clinic_last = format!("第 {} 日夜结：原有 {previous} 人，新到 {} 人，接诊 {} 人，余 {} 人。新增来源为常来 2 人{factors}{partition}。",
            self.day, self.clinic_new, self.clinic_seen, self.clinic_waiting);
        let ledger = &self.clinic_last;
        if self.clinic_waiting >= CLINIC_WATCH_COUNT && !self.shelter_warning_active {
            self.shelter_warning_active = true;
            notices.push(Msg::new(Kind::Warn, format!("{ledger}走访赈棚可安排分队，延医施药可加快诊治。"))
                .bulletin(Bulletin::Health, "病坊人多"));
        }
        if self.clinic_waiting >= CLINIC_OVERLOAD_COUNT && !self.clinic_overload_reported {
            self.clinic_overload_reported = true;
            let follow = if self.clinic_pressure_enabled { "若连续两夜待诊都在 26 人或以上，延误诊治会额外推高疫势、拖累民心。" }
                else { "" };
            notices.push(Msg::new(Kind::Warn, format!("{ledger}{follow}要疏开队伍，若仍有人积压，就加派医药。"))
                .bulletin(Bulletin::Health, "病坊积压"));
        }
        if self.clinic_pressure_enabled {
            self.clinic_overload_nights = if self.clinic_waiting >= CLINIC_OVERLOAD_COUNT { self.clinic_overload_nights + 1 } else { 0 };
            let pressure = Self::clinic_pressure(self.clinic_waiting, self.clinic_overload_nights);
            if pressure > 0.0 {
                self.plague = (self.plague + pressure).min(100.0);
                self.morale = (self.morale - 0.35).max(0.0);
                if self.clinic_overload_nights == 2 {
                    notices.push(Msg::new(Kind::Bad, format!("{ledger}连续两夜有至少 26 人待诊，本夜额外推高疫势 {:.2}，民心 −0.35。延医施药可多接诊；走访后分棚可减少新来的人。", pressure))
                        .bulletin(Bulletin::Health, "病坊延误"));
                }
            }
        }
        if self.clinic_waiting < 18 { self.clinic_overload_reported = false; }
        if self.clinic_waiting < 6 { self.shelter_warning_active = false; }
    }

    /// 子正记一日收支，堤身浸泡与粮疫仍按日结算。
    pub fn settle_day(&mut self) -> (Vec<Msg>, f64) {
        let mut m = Vec::new();
        let prior_ill_leave = self.clinic_crew_loss(self.clinic_waiting);
        let rain = self.rain;
        // 方略与祭典都会落到堤身：一个让岁修更实，一个让河工多守几夜。
        let old_dike = self.strategy == 3;
        let blessed = self.bless > 0;
        let calm = self.standdown > 0;
        let water = self.water;
        // 堤身：逐段浸泡、损耗，隐患暗长。
        let mut wear = [0.0; 4];
        for (i, actual) in wear.iter_mut().enumerate() {
            let s = &mut self.sections[i];
            s.wet = (s.wet + rain * 7.0 - 4.0).clamp(0.0, 100.0);
            // 久浸的土自己会塌：水越高、浸得越透，堤身每天都在变薄。
            let mut decay = (0.005 + rain * 0.008 + s.wet * 0.00025) * s.soil;
            if old_dike {
                decay *= 0.88;
            }
            let old_height = s.dike;
            s.dike = (s.dike - decay).max(0.6);
            *actual = old_height - s.dike;
            if s.hazard > 0.0 {
                let mut grow = if water > s.dike - 0.8 {
                    0.016 + s.wet * 0.00035
                } else {
                    0.003
                };
                if blessed {
                    grow *= 0.35;
                }
                if old_dike {
                    grow *= 0.60;
                }
                if calm {
                    grow *= 0.75;
                }
                s.hazard = (s.hazard + grow).min(1.0);
            } else if water > s.dike - 0.8 {
                // 水位贴着堤顶走，新裂缝会自己冒出来。
                let mut fresh = 0.016 + s.wet * 0.00035;
                if calm {
                    fresh *= 0.75;
                }
                s.hazard = fresh.min(1.0);
            }
        }
        self.dike_wear_last = Some(wear);
        if blessed {
            m.push(Msg::new(
                Kind::Good,
                "祭毕分胙，河工领了酒肉，夜里巡得更勤，堤脚没有新响动。",
            ));
        }
        if self.rng.chance(0.30) {
            let mut k = 0;
            let mut best = -1.0;
            for i in 0..4 {
                if self.sections[i].hazard > best {
                    best = self.sections[i].hazard;
                    k = i;
                }
            }
            if best > 0.15 {
                let name = if self.rng.chance(0.68) {
                    SEC_NAMES[k]
                } else {
                    SEC_NAMES[(k + 1 + (self.rng.next_f() * 3.0) as usize) % 4]
                };
                m.push(Msg::new(
                    Kind::Warn,
                    format!("夜巡人从{}方向听见闷响，雨里辨不清是哪一段。可先巡堤查险，看有没有冒浑水或塌陷。", name),
                ).bulletin(Bulletin::River, "堤下异响"));
            }
        }
        self.sync();
        // 米价：水涨则贵，积久则腾。
        let mut pd = match (self.revised_balance, self.flood > 0.0) {
            (true, true) => 0.014,
            (true, false) => 0.0072,
            (false, true) => 0.010,
            (false, false) => 0.0018,
        };
        let need = self.daily_grain_need();
        if self.midseason_relief {
            self.settle_market_supply(need, &mut m);
        } else {
            if self.livelihood_watch && self.day >= 44 && self.grain < need * 30.0 { pd += 0.010; }
            self.price = self.market_price_modifiers((self.price * (1.0 + pd)).clamp(0.22, 1.4), self.day);
        }
        if self.report > 0 {
            self.report -= 1;
        }

        // 粮：人口与夫役
        if self.midseason_relief {
            self.report_market_price(&mut m);
        } else if self.livelihood_watch {
            if !self.market_warning_active && self.price >= 0.58 {
                self.market_warning_active = true;
                m.push(Msg::new(Kind::Warn, "今夜米价已过五钱八分。先查主仓余粮和渡船归期，再看能否开仓平粜。")
                    .bulletin(Bulletin::Market, "粮价预警"));
            } else if self.price < 0.53 {
                self.market_warning_active = false;
            }
        }
        let grain_before_meals = self.grain;
        self.grain -= need;
        let starving = self.grain < 0.0;
        if starving {
            self.grain = 0.0;
        }

        // 疫气
        let streets_flooded = self.flood > 0.0;
        let prior_plague = self.plague;
        let terms = self.plague_night_terms(self.day, streets_flooded, starving, self.day < self.queues_orderly_until);
        let changed = prior_plague + terms.iter().map(|&(_, change)| change).sum::<f64>();
        if streets_flooded { self.flood -= 1.0; }
        self.plague = changed.clamp(0.0, 100.0);
        let after_exposure = self.plague;
        if self.midseason_relief {
            self.settle_clinic(streets_flooded, starving, &mut m);
        } else if self.livelihood_watch {
            if !self.shelter_warning_active && self.plague >= SHELTER_HEALTH_WARNING {
                self.shelter_warning_active = true;
                m.push(Msg::new(Kind::Warn, "病坊报候诊的人又多了。先查积水和安置棚，再决定分队或施药。")
                    .bulletin(Bulletin::Health, "病坊人多"));
            } else if self.plague < SHELTER_HEALTH_WARNING - 3.0 {
                self.shelter_warning_active = false;
            }
        }
        let mut reasons = terms.iter().filter(|&&(_, change)| change != 0.0)
            .map(|&(cause, change)| format!("{cause} {change:+.2}")).collect::<Vec<_>>();
        let bounded = after_exposure - changed;
        if bounded.abs() > 1e-9 { reasons.push(format!("指数边界修正 {bounded:+.2}")); }
        let delay = self.plague - after_exposure;
        if delay > 0.0 { reasons.push(format!("候诊积压 {delay:+.2}")); }
        self.plague_last = format!("第 {} 日夜结，疫势 {:.2} → {:.2}（{:+.2}）。{}。",
            self.day, prior_plague, self.plague, self.plague - prior_plague, reasons.join("、"));


        // 民心
        let drift = (50.0 - self.morale) * 0.02;
        // 民情五方：离心者拖累全局。
        for f in self.factions.iter_mut() {
            f.value = (f.value + (50.0 - f.value) * FACTION_DRIFT).clamp(0.0, 100.0);
        }
        // 一强一弱不是两条并排的数字：强弱悬殊，街面上的人心会被两边一起撕。
        let (top, lowi, spread) = self.power_rank();
        let tilt = tilt_morale_loss(spread);
        if tilt > 0.0 {
            self.factions[lowi].value = (self.factions[lowi].value - TILT_TRUST_LOSS).max(0.0);
            if self.day % 7 == 0 {
                m.push(Msg::new(Kind::Warn, format!(
                    "{}势盛，{}受压。今夜结算时两方相差 {:.1} 点，势倾项扣民心 {:.2} 点、弱方信任 {:.2} 点。",
                    self.factions[top].name, self.factions[lowi].name, spread, tilt, TILT_TRUST_LOSS
                )).bulletin(Bulletin::Papers, "五方势倾"));
            }
        }
        let low = self.factions.iter().map(|f| f.value).fold(100.0, f64::min);
        let mut anger = 0.0;
        if low < 22.0 {
            anger = (22.0 - low) * 0.04;
        }
        self.morale = (self.morale + drift - anger - tilt).clamp(0.0, 100.0);
        // 五方都还肯卖面子，城里就有一股拾遗补缺的余力。
        if self.factions.iter().all(|f| f.value > 55.0) {
            self.morale = (self.morale + 0.30).clamp(0.0, 100.0);
        }
        if low < 18.0 {
            let warning = match self.angry().name {
                "士绅" => "几家私仓关了门，县里派去劝赈的人空手回来。",
                "农户" => "里正把点役册留在县门口，几个村不肯再出丁壮。",
                "商贾" => "粮行伙计卸了招牌，市口几处米铺都不开门。",
                "流民" => "棚户围住发粥处，催县里当众查清粮从哪儿断的。",
                _ => "堤上没人接夜班，带班河工只好把油灯挑得更高。",
            };
            m.push(Msg::new(Kind::Bad, warning).bulletin(Bulletin::Market, "一方离心"));
        }

        // 米价与疫气不只是栏上的数字：贵则伤民，疫久则伤市。
        if self.civic_pressure {
            let hardship = self.market_hardship(self.price, self.market_stock);
            if hardship > 0.0 {
                let household_cost = hardship * if self.porridge_relief_active() { 0.35 } else { 1.0 };
                self.morale = (self.morale - 1.45 * household_cost).max(0.0);
                self.shift_fac("流民", -1.10 * household_cost);
            } else if self.market_stock > MARKET_WATCH_STOCK {
                self.morale = (self.morale + 0.20).min(100.0);
            }
        } else if self.price >= 0.80 {
            self.morale = (self.morale - 1.0).clamp(0.0, 100.0);
            self.shift_fac("流民", -0.6);
            if !self.midseason_relief && self.day % 4 == 0 {
                m.push(Msg::new(Kind::Bad, "米价过了八钱，买不起的人聚在粮行门口，人心又落一分。").bulletin(Bulletin::Market, "米行聚众"));
            }
        } else if self.price >= 0.68 {
            self.morale = (self.morale - 0.35).clamp(0.0, 100.0);
            self.shift_fac("流民", -0.2);
        } else if self.price <= 0.45 {
            self.morale = (self.morale + 0.35).clamp(0.0, 100.0);
            self.shift_fac("商贾", -0.15);
            self.shift_fac("农户", 0.15);
        }
        if self.plague > self.plague_market_threshold() {
            self.morale = (self.morale - 0.8).clamp(0.0, 100.0);
            self.shift_fac("商贾", -0.4);
            if self.day % 3 == 0 {
                let note = if self.livelihood_balance {
                    "疫势已过 55。疫气不散，出门做买卖的人少了。今夜另减民心 0.8、商贾信任 0.4。先派差施药，再看哪里积水、哪里棚户还挤。"
                } else {
                    "疫气不散，铺面关了一半，连卖药的人都少了。"
                };
                m.push(Msg::new(Kind::Bad, note).bulletin(Bulletin::Health, "疫势及市"));
            }
        }

        // 仁声在外：城门不闭，则流民自来；人心已散，则百姓自去。
        if self.day % 9 == 0 {
            if self.day >= self.admission_closed_until && self.morale > 56.0 && self.fac("流民") > 42.0 {
                let n = 600.0 + self.rng.range(0.0, 500.0);
                self.pop += n;
                self.plague += 0.8;
                m.push(Msg::new(
                    Kind::Good,
                    format!("邻县闻汴州不闭城门，又有流民{}口扶老携幼来投。", fmt_n(n)),
                ).bulletin(Bulletin::Relief, "邻境灾户到城"));
            } else if self.morale < 34.0 {
                let n = 400.0 + self.rng.range(0.0, 300.0);
                self.take_departures(n);
                m.push(Msg::new(
                    Kind::Warn,
                    format!("城中人心惶惶，{}口连夜弃家而去。", fmt_n(n)),
                ).bulletin(Bulletin::Relief, "住户连夜离城"));
            }
        }

        // 饿殍与疫死
        if starving {
            let d = self.pop * 0.004;
            self.pop -= d;
            self.dead += d;
            self.morale = (self.morale - 3.2).clamp(0.0, 100.0);
            m.push(Msg::new(Kind::Bad, format!("官仓没能发够当夜口粮，报饥亡{}人。先查高仓能否调粮，若要外采，再看渡船多久能回。", fmt_n(d))).bulletin(Bulletin::Grain, "仓粮告罄"));
        }
        if self.plague > 48.0 {
            let d = self.pop * (self.plague - 48.0) * 0.00007;
            self.pop -= d;
            self.dead += d;
            m.push(Msg::new(Kind::Bad, format!("病坊报有{}人病亡。疫势已越过病亡线，出差前可看哪里积水、候诊有多少，再安排照料与施药。", fmt_n(d))).bulletin(Bulletin::Health, "病坊急报"));
        }

        let assessment = self.tax_assessment(self.day, self.flood > 0.0, self.plague, self.price, self.market_stock);
        let tax = assessment.collected;
        self.silver += tax;
        let grain_used = grain_before_meals - self.grain;
        let mut close_note = format!("主仓发口粮 {} 石。{}", fmt_n(grain_used), assessment.note(false));
        if starving {
            close_note.push_str(&format!("口粮另缺 {} 石。", fmt_n(need - grain_used)));
        }
        let short = assessment.normal - tax >= 12.0 || self.fac("士绅") > 78.0 && assessment.normal > tax;
        let night_title = if short { crate::accounts::SHORT_TAX } else { crate::accounts::NIGHTLY };
        m.push(Msg::new(Kind::Info, close_note).accounts(night_title, tax, -grain_used, short));

        if self.cover_up && self.day >= self.cover_due {
            self.cover_up = false;
            self.court = (self.court + 2.0).clamp(0.0, 100.0);
            m.push(Msg::new(Kind::Info, "『堤工完固』的奏报无人追究，御史登舟回京。").bulletin(Bulletin::Papers, "御史返京"));
        }

        // 旧怨：欠下的总会来讨，讨过一次才消一笔。
        let ill_leave = self.clinic_crew_loss(self.clinic_waiting);
        let mut withheld_labor = ill_leave;
        if ill_leave > prior_ill_leave {
            m.push(Msg::new(Kind::Warn, format!("病坊还有 {} 人候诊。患病或照料家人的夫役，明早点名少到 {:.0} 人。", self.clinic_waiting, ill_leave))
                .bulletin(Bulletin::Health, "病坊拖累点役"));
        }
        for i in 0..self.factions.len() {
            if self.factions[i].grudge <= 0 {
                continue;
            }
            let p = 0.07 + self.factions[i].grudge as f64 * 0.05;
            if !self.rng.chance(p) {
                continue;
            }
            let name = self.factions[i].name;
            self.factions[i].grudge -= 1;
            match name {
                "士绅" => {
                    self.price = (self.price * 1.035).min(1.4);
                    m.push(Msg::new(Kind::Warn, "几家粮行推说仓里受潮，迟迟不开门。米价又抬了一线。").bulletin(Bulletin::Market, "粮行迟开"));
                }
                "商贾" => {
                    let surcharge = self.silver.min(35.0);
                    self.silver -= surcharge;
                    m.push(Msg::new(Kind::Warn, format!("先前的旧怨未清，船户追讨脚钱，库里实支 {} 两。", fmt_n(surcharge)))
                        .bulletin(Bulletin::Boat, "船户追讨脚钱")
                        .accounts("船户追讨脚钱", -surcharge, 0.0, true));
                }
                "农户" => {
                    withheld_labor += 4.0;
                    m.push(Msg::new(Kind::Warn, "几个村把丁壮留在自家田上，明早少到四人。").bulletin(Bulletin::Field, "村里留人顾田"));
                }
                "流民" => {
                    self.morale = (self.morale - 1.5).clamp(0.0, 100.0);
                    m.push(Msg::new(Kind::Warn, "城根下的棚子里传出怨话，说官府的粥一日比一日稀。").bulletin(Bulletin::Relief, "粥棚怨言"));
                }
                _ => {
                    let k = self.weakest();
                    self.sections[k].wet = (self.sections[k].wet + 4.0).min(100.0);
                    m.push(Msg::new(Kind::Warn, "河工只做份内的活，最薄那一段没人肯多看一眼。").bulletin(Bulletin::River, "河工缩班"));
                }
            }
        }
        self.sync();

        // 五方的账在日末结：谁被得罪、谁会联手，都在这里见分晓。
        for note in self.tick_politics() {
            m.push(note);
        }

        if self.bless > 0 {
            self.bless -= 1;
        }
        if self.standdown > 0 {
            self.standdown -= 1;
        }
        (m, withheld_labor)
    }

    pub fn check_outcome(&mut self, last_night: bool) {
        let low_fac = self.factions.iter().map(|f| f.value).fold(100.0, f64::min);
        if self.ending.is_none() && (last_night || self.breach >= 2 || self.court < 15.0
            || self.pop < self.pop0 * 0.35 || self.morale <= 0.5
            || (low_fac < 12.0 && self.morale < 35.0)) {
            self.ending = Some(self.judge());
        }
    }

    pub fn advance_day(&mut self, withheld: f64, occupied: f64, extra: f64) {
        debug_assert!(self.ending.is_none() && self.day < DAYS);
        self.day += 1;
        self.begin_day();
        self.labor = (self.labor - withheld - occupied - self.field_leave_on(self.day) + extra).max(0.0);
    }

    #[cfg(test)]
    pub fn end_day(&mut self) -> Vec<Msg> {
        let (notes, withheld) = self.settle_day();
        self.check_outcome(self.day >= DAYS);
        if self.ending.is_none() { self.advance_day(withheld, 0.0, 0.0); }
        notes
    }

    pub fn labor_petition(&self) -> Option<Ultimatum> {
        self.polity.ultimatum.filter(|u| self.labor_petitions && u.kind == 1)
    }

    pub fn field_leave_on(&self, day: u32) -> f64 {
        if self.polity.labor_reply == Some(LaborReply::ReturnToFields)
            && self.labor_petition().is_some_and(|u| day <= u.due)
        {
            FIELD_LEAVE_CREW
        } else {
            0.0
        }
    }

    pub fn answer_labor_petition(&mut self, reply: LaborReply) -> Result<Msg, &'static str> {
        let Some(terms) = self.labor_petition() else { return Err("眼下没有劳役联呈。"); };
        if self.polity.labor_reply.is_some() { return Err("这份联呈已经回批。"); }
        let note = match reply {
            LaborReply::ReturnToFields => {
                if self.labor < FIELD_LEAVE_CREW { return Err("眼下可调人手不足十二人。"); }
                self.labor -= FIELD_LEAVE_CREW;
                // 公开回批，不记作私下向一方示好。
                self.factions[terms.a].value = (self.factions[terms.a].value + LABOR_PETITION_TRUST).min(100.0);
                format!("王里正领十二人回田。到第 {} 日夜结前，点役仍给这班人留假。老杜重新排班，请县里到期还留足二十六名可调夫役。", terms.due)
            }
            LaborReply::KeepCrews => {
                self.shift_fac("农户", -LABOR_PETITION_TRUST);
                "老杜照原册留班。王里正把缺人耕作的几户记了下来，只肯等到期再核。县里须停征满三日，并留足二十六名可调夫役。".into()
            }
        };
        self.polity.labor_reply = Some(reply);
        Ok(Msg::new(Kind::Info, note).bulletin(Bulletin::Papers, "劳役联呈回批"))
    }

    pub fn ultimatum_progress(&self) -> Option<String> {
        let u = self.polity.ultimatum?;
        let progress = match u.kind {
            0 => format!("市价 {:.2} 两／石（须至少 0.38）。{}",
                self.price, if self.last_granary >= u.formed { "联呈以来已平粜，须留够停卖的三日。" } else { "联呈以来未平粜。" }),
            1 if self.labor_petitions => {
                let reply = match self.polity.labor_reply {
                    Some(LaborReply::ReturnToFields) => "已批十二人回田，休至本次联呈夜结。".to_owned(),
                    Some(LaborReply::KeepCrews) => "已批保留原堤班。".to_owned(),
                    None => "点役册待回批。".to_owned(),
                };
                let stopped = self.day.saturating_sub(self.last_conscript).min(3);
                format!("{reply} 停征已满 {stopped}／3 日。可调夫役 {:.0} 人，到期须至少 {LABOR_PETITION_MIN_CREW:.0} 人。", self.labor)
            }
            1 => format!("可调夫役 {:.0} 人（到期须至少 26 人）。{}",
                self.labor, if self.last_conscript >= u.formed { "联呈以来已点役，须留够停征的三日。" } else { "联呈以来未点役。" }),
            _ if self.last_porridge >= u.formed || self.last_granary >= u.formed =>
                "赈粥或平粜已办成，留意到期回文。".into(),
            _ => format!("市价 {:.2} 两／石。尚未收到开粥或平粜的办结回报。", self.price),
        };
        Some(progress)
    }

    pub fn ultimatum_text(&self) -> Option<String> {
        let u = self.polity.ultimatum?;
        let who = match u.kind {
            0 => "士绅与商贾",
            1 => "农户与河工",
            _ => "流民与商贾",
        };
        let demand = match u.kind {
            0 => "三日内不再平粜，市价不低于三钱八分",
            1 if self.labor_petitions => "回批点役册，停征满三日，夜结前留足二十六名可调夫役",
            1 => "三日内不再征夫，堤上留足二十六人",
            _ => "两日内平粜或开粥",
        };
        Some(format!("{who}联手：{demand}。第{}日答复。", u.due))
    }

    fn shelters_underfed(&self) -> bool {
        self.revised_balance && self.grain < self.daily_grain_need() * 7.0
            && (self.flood > 0.0 || self.sheltered > self.pop * 0.05)
    }

    pub fn next_coalition_night(&self) -> u32 {
        self.day.max(self.first_coalition_night())
    }

    pub fn labor_grievances_on(&self, day: u32) -> bool {
        self.recent_grievance(1, day) && self.recent_grievance(4, day)
    }

    fn first_coalition_night(&self) -> u32 {
        FIRST_COALITION_NIGHT.max(self.polity.next_check).max(self.polity.last_coalition + 10)
    }

    fn recent_grievance(&self, side: usize, day: u32) -> bool {
        self.grievance_day[side] > 0 && day.saturating_sub(self.grievance_day[side]) <= GRIEVANCE_WINDOW
    }

    fn recent_conscription(&self, day: u32) -> bool {
        self.labor_petitions && self.last_conscript > 0
            && day.saturating_sub(self.last_conscript) <= GRIEVANCE_WINDOW
    }

    fn conscription_conditions(&self, day: u32) -> (bool, bool, bool) {
        (self.draft_count >= 2, self.fac("农户") < DRAFT_FARMER_LIMIT,
            self.fac("河工") < DRAFT_CREW_LIMIT || self.recent_conscription(day))
    }

    pub fn conscription_outlook(&self) -> String {
        if let Some(u) = self.polity.ultimatum {
            return if u.kind == 1 {
                format!("劳役联呈已到。请在第 {} 日夜结前进五方议事查看条件。", u.due)
            } else {
                "眼下已有另一份联呈，须等这份了结及复查期过后，才会另收劳役联呈。".into()
            };
        }
        let night = self.next_coalition_night();
        if night >= DAYS {
            return "百日交接前已无下一次可处理的联呈窗口。".into();
        }
        let mut note = format!("劳役联呈最早第 {} 天 00:00 收到（第 {night} 天夜结核对）。", night + 1);
        let (two_drafts, farmers_low, second_condition) = self.conscription_conditions(night);
        let both_resent = self.labor_grievances_on(night);
        if let Some((_, _, kind)) = self.coalition_candidate(night) {
            if kind == 1 {
                note.push_str("按眼下关系，已具备条件；以届时实算为准。");
            } else {
                let who = if kind == 0 { "士绅和商贾" } else { "流民和商贾" };
                note.push_str(&format!("按眼下关系，{who}的联呈会先排到，劳役联呈要再等。"));
            }
        } else {
            note.push_str("按眼下关系，届时尚差条件。");
        }
        if both_resent {
            note.push_str("农户、河工最近八日都受过损，可由这条路径联呈。");
            return note;
        }
        let farmers = self.fac("农户");
        let crew = self.fac("河工");
        let drafts = if two_drafts { "已达两次" } else { "还未到两次" };
        let farmer_check = if farmers_low { "已低于 52" } else { "还须低于 52" };
        let crew_check = if self.recent_conscription(night) { "最近一次征夫到核对时仍在八日内".to_string() }
            else if second_condition { format!("河工信任 {crew:.1}，已低于 58") }
            else if self.labor_petitions { format!("河工信任 {crew:.1}，还须低于 58，或最近一次征夫在八日内") }
            else { format!("旧局须河工信任低于 58，眼下 {crew:.1}") };
        note.push_str(&format!("征夫已办 {} 次（{drafts}）；农户信任 {farmers:.1}（{farmer_check}）；{crew_check}。", self.draft_count));
        note
    }

    pub fn coalition_candidate(&self, day: u32) -> Option<(usize, usize, u8)> {
        if self.polity.ultimatum.is_some() || day < self.first_coalition_night() { return None; }
        let recent = |i| self.recent_grievance(i, day);
        let (two_drafts, farmers_low, second_condition) = self.conscription_conditions(day);
        if recent(0) && recent(2) { Some((0, 2, 0)) }
        else if self.labor_grievances_on(day) { Some((1, 4, 1)) }
        else if recent(3) && recent(2) { Some((3, 2, 2)) }
        else if self.sold_count + self.levy_count >= 3 && self.fac("士绅") < 50.0 && self.fac("商贾") < 55.0 { Some((0, 2, 0)) }
        else if two_drafts && farmers_low && second_condition { Some((1, 4, 1)) }
        else if (self.price >= 0.72 && self.fac("流民") < 45.0) || (self.shelters_underfed() && self.fac("流民") < 52.0) { Some((3, 2, 2)) }
        else { None }
    }

    /// 五方不是五根分数条：被同一件事得罪的两方会联手，给你一个期限。
    /// 期限前办成他们要求的，同盟自散；办不成，就罢市、抗役或抢粮。
    pub fn tick_politics(&mut self) -> Vec<Msg> {
        let mut m = Vec::new();
        let day = self.day;
        let mut resolved = false;

        if let Some(u) = self.polity.ultimatum {
            let ga = self.gift_day[u.a] > u.formed;
            let gb = self.gift_day[u.b] > u.formed;
            if ga != gb {
                // 分而治之：私下许了一方好处，另一方便觉得被卖了。
                let (a, b) = if ga { (u.a, u.b) } else { (u.b, u.a) };
                self.shift_fac(self.factions[a].name, 6.0);
                self.shift_fac(self.factions[b].name, -9.0);
                let an = self.factions[a].name;
                let bn = self.factions[b].name;
                m.push(Msg::new(Kind::Info, format!(
                    "{an}得了县里的私下许诺，先退了。{bn}看明白这一层，拂袖而去：『原来只拿我们当筹码。』同盟散了，这笔账另记。"
                )).bulletin(Bulletin::Papers, "同盟散去"));
                self.polity.ultimatum = None;
                self.polity.labor_reply = None;
                self.polity.next_check = day + 8;
                self.polity.last_coalition = day;
                resolved = true;
            } else if day >= u.due {
                let met = match u.kind {
                    0 => self.price >= 0.38 && day.saturating_sub(self.last_granary) > 2,
                    1 => day.saturating_sub(self.last_conscript) >= 3 && self.labor >= LABOR_PETITION_MIN_CREW
                        && (!self.labor_petitions || self.polity.labor_reply.is_some()),
                    _ => (self.price <= 0.62 && !self.shelters_underfed())
                        || self.last_porridge >= u.formed || self.last_granary >= u.formed,
                };
                if met {
                    self.shift_fac("士绅", 3.0);
                    self.shift_fac("商贾", 3.0);
                    self.shift_fac("农户", 3.0);
                    self.shift_fac("河工", 3.0);
                    self.shift_fac("流民", 3.0);
                    m.push(Msg::new(Kind::Good, match u.kind {
                        0 => "三日过去，粮行重开了半扇门。沈敬之与钱掌柜各自回话，米价同盟没有再提。",
                        1 if self.polity.labor_reply == Some(LaborReply::ReturnToFields) =>
                            "回田的一班人赶上了农事，堤上也留够了人。王里正和老杜一道把点役册销了。",
                        1 if self.polity.labor_reply == Some(LaborReply::KeepCrews) =>
                            "堤上按原册留足了人，县里三日未再抽丁。王里正销了这一份联呈，册上仍记着那些误过农时的人家。",
                        1 => "堤上留足了人，村里也没再被点役。王里正把老人领回去，老杜照旧带班。",
                        _ => "粥棚的火没断，粮行门口的人散了。周三说：『这回棚里确实有饭开了。』",
                    }).bulletin(Bulletin::Papers, "同盟如期待复"));
                } else {
                    match u.kind {
                        0 => {
                            self.polity.market_closed = day + 3;
                            self.price = (self.price * 1.06).min(1.4);
                            self.shift_fac("士绅", -5.0);
                            self.shift_fac("商贾", -5.0);
                            m.push(Msg::new(Kind::Bad,
                                "粮行一齐上了门板，市上只见价，不见米。罢市期间，商税按当日常额的四成半计，米价还要往上走。").bulletin(Bulletin::Market, "粮行罢市"));
                        }
                        1 => {
                            self.polity.work_slow = day + 3;
                            self.shift_fac("农户", -5.0);
                            self.shift_fac("河工", -5.0);
                            let note = if self.labor_petitions {
                                let mut unmet = Vec::new();
                                if self.polity.labor_reply.is_none() { unmet.push("点役册未回批"); }
                                if day.saturating_sub(self.last_conscript) < 3 { unmet.push("未停征满三日"); }
                                if self.labor < LABOR_PETITION_MIN_CREW { unmet.push("可调夫役不足二十六人"); }
                                format!("夜结查册：{}。天一亮，老杜说：『人可以来，活干不动。』到第 {} 日点役前，加筑、浚河和开渠的成效都会打折。",
                                    unmet.join("、"), self.polity.work_slow)
                            } else {
                                "天一亮，堤上只到了三成人。王里正把点役册留在县门口，老杜蹲在堤脚抽烟：『人可以来，活干不动。』往后三日加筑、浚河都出工不出力。".into()
                            };
                            m.push(Msg::new(Kind::Bad, note).bulletin(Bulletin::River, "堤工抗役"));
                        }
                        _ => {
                            let grain_before = self.grain;
                            let silver_before = self.silver;
                            self.grain = (self.grain * 0.90).max(0.0);
                            self.silver = (self.silver - 180.0).max(0.0);
                            self.morale = (self.morale - 6.0).clamp(0.0, 100.0);
                            self.shift_fac("流民", -2.0);
                            self.shift_fac("商贾", -5.0);
                            let grain_lost = grain_before - self.grain;
                            let silver_lost = silver_before - self.silver;
                            m.push(Msg::new(Kind::Bad, format!(
                                "联呈期限已过，粮行后门被撞开。差役赶到时人已散去，核账损粮 {} 石、失银 {} 两。",
                                fmt_n(grain_lost), fmt_n(silver_lost)))
                                .bulletin(Bulletin::Grain, "粮行遭抢")
                                .accounts("粮行遭抢", -silver_lost, -grain_lost, true));
                        }
                    }
                }
                self.polity.ultimatum = None;
                self.polity.labor_reply = None;
                self.polity.next_check = day + 9;
                self.polity.last_coalition = day;
                resolved = true;
            }
        }

        if !resolved {
            if let Some((a, b, kind)) = self.coalition_candidate(day) {
                let due = day + if kind == 2 { 2 } else { 3 };
                self.polity.ultimatum = Some(Ultimatum { a, b, kind, formed: day, due });
                self.polity.next_check = due + 5;
                let msg = match kind {
                    0 => Msg::new(Kind::Warn, "沈敬之怕佃户卖粮所得不够交租，钱掌柜怕低价卖粮收不回运费。两人一道来请县里三日内停下官仓低价卖米，还要保住来函上的价底；到期照县里实际所办答复。"),
                    1 if self.labor_petitions => Msg::new(Kind::Warn,
                        "王里正把各村出役的名册铺在案上。几户人家再等不到人回去，手里的田就要误过农时。老杜指着值守的名字：眼下工班也不能撤空。两人等县里回批，请在五方议事看点役册。"),
                    1 => Msg::new(Kind::Warn, "王里正怕再抽人会耽误农时，老杜怕已值守的人散班，两人到县里讲的是同一拨人怎么分。县里可以暂缓征夫，仍须在期限前把现有守堤人手留够。"),
                    _ => Msg::new(Kind::Warn, if self.shelters_underfed() {
                        "城根下的棚户围住了粮行，钱掌柜的伙计把门板上了。周三挤到阶前：『新来的几棚还在等粮。大人再不开粥，今夜就要出事。』"
                    } else {
                        "城根下的棚户围住了粮行，钱掌柜的伙计把门板上了。周三挤到阶前：『如今的米价，谁吃得起？大人再不开粥，今夜就要出事。』"
                    }),
                };
                let topic = match kind { 0 => Bulletin::Market, 1 => Bulletin::River, _ => Bulletin::Relief };
                m.push(msg.bulletin(topic, "两方联呈"));
                m.push(Msg::new(Kind::Info, self.ultimatum_text().unwrap_or_default())
                    .bulletin(topic, "联呈限期"));
            }
        }
        m
    }

    pub fn river_risk(&mut self) -> Vec<Msg> {
        let Some((msg, _)) = self.check_breach() else { return Vec::new() };
        let mut notes = vec![msg];
        self.court = (self.court - 6.0).clamp(0.0, 100.0);
        if self.cover_up {
            self.cover_up = false;
            self.court = (self.court - 22.0).clamp(0.0, 100.0);
            notes.push(Msg::new(Kind::Bad, "御史在城中，亲眼见了决口。你对他说过的『安澜』，如今一个字也收不回。").bulletin(Bulletin::Papers, "御史亲见决口"));
        }
        if self.breach >= 2 && self.ending.is_none() { self.ending = Some(self.judge()); }
        notes
    }

    pub const NEAR_CREST_MARGIN: f64 = 0.15;

    pub fn bank_breach_risk_today(&self, i: usize) -> f64 {
        let bank = &self.sections[i];
        let pressure = self.pressure(i);
        let excess = pressure - bank.dike;
        if excess > 0.0 { return 0.20 + excess * 0.65; }
        let ratio = pressure / bank.dike.max(0.6);
        if self.revised_balance {
            let head = ((ratio - 0.72) / 0.28).clamp(0.0, 1.0);
            let seepage = 0.00008 + head * ((bank.wet / 100.0).powi(2) * 0.0025 + bank.hazard.powi(2) * 0.024);
            if self.river_relief_balance {
                // 风险从贴顶带的外缘渐升，在余量为零时接上漫顶规则。
                let near = (1.0 + excess / Self::NEAR_CREST_MARGIN).clamp(0.0, 1.0);
                seepage + (0.20 - seepage) * near.powi(4)
            } else {
                seepage
            }
        } else {
            0.0005 + (bank.wet / 100.0).powi(2) * 0.003 + bank.hazard * 0.028 * ratio
        }
    }

    pub const BANK_WATCH_RISK: f64 = 0.0015;

    pub fn bank_risk(&self, i: usize) -> BankRisk {
        if self.breach > 0 && self.breach_sec == i && self.mouth < 3 { return BankRisk::Open; }
        let chance = self.bank_breach_risk_today(i);
        if chance >= 0.02 { BankRisk::High }
        else if chance >= Self::BANK_WATCH_RISK { BankRisk::Medium }
        else { BankRisk::Low }
    }

    pub fn bank_hazard_grade(&self, i: usize) -> &'static str {
        let hazard = self.sections[i].hazard;
        if hazard >= 0.50 { "重" } else if hazard >= 0.15 { "中" } else { "轻" }
    }

    pub fn bank_head_components(&self, i: usize) -> String {
        let bank = &self.sections[i];
        format!("河道水位 {:.2} 丈，河段偏差 {:+.2} 丈，暗患折算 +{:.2} 丈。",
            self.water, bank.bias, bank.hazard * 0.45)
    }

    pub fn bank_wear_reading(&self, i: usize) -> String {
        let wear = self.dike_wear_last.map_or_else(|| "尚无夜结磨损记录。".into(),
            |parts| format!("昨夜堤顶实际降低 {:.2} 尺。", parts[i] * 10.0));
        format!("{}本段土质系数 {:.2}。夜结按雨势、浸透及土质计损，缮完故堤可减磨损。",
            wear, self.sections[i].soil)
    }

    fn check_breach(&mut self) -> Option<(Msg, usize)> {
        let mut hit = None;
        for i in 0..4 {
            // 敞口还在进水，只能在下一段冲开或合龙后复溃时再记一次。
            if self.revised_balance && self.breach > 0 && self.breach_sec == i && self.mouth < 3 {
                continue;
            }
            let p = self.bank_breach_risk_today(i);
            // 将原日风险折成逐时风险，水势不变时全天风险相同。
            let per_hour = 1.0 - (1.0 - p.clamp(0.0, 0.97)).powf(1.0 / 24.0);
            if self.rng.chance(per_hour) {
                hit = Some(i);
                break;
            }
        }
        let i = hit?;
        let overtopped = self.pressure(i) > self.sections[i].dike;
        let risk = self.bank_risk(i).label();
        let evidence = format!("决口前，{}顶高 {:.2} 丈，折算水势 {:.2} 丈，余量 {:+.1} 尺，浸透 {:.0}／100，暗患{}，险度{}。{}",
            SEC_NAMES[i], self.sections[i].dike, self.pressure(i), self.bank_clearance(i) * 10.0,
            self.sections[i].wet, self.bank_hazard_grade(i), risk, self.bank_head_components(i));
        let (mut kill_pct, grain_loss, plague_add, tail) = match i {
            0 => (if self.evacuated { 0.035 } else { 0.090 }, 0.30, 12.0, "西堤先溃，上游之水直灌城西"),
            1 => (if self.evacuated { 0.045 } else { 0.110 }, 0.35, 15.0, "北堤溃决，城北尽成泽国"),
            2 => (if self.evacuated { 0.030 } else { 0.070 }, 0.22, 10.0, "东堤塌陷，东郊良田一夜尽没"),
            _ => (if self.evacuated { 0.060 } else { 0.150 }, 0.42, 20.0, "南堤漫决，浊水直逼内城"),
        };
        // 徙民让水：人先上了高阜，水来时少死一成半。
        if self.strategy == 1 {
            kill_pct *= 0.85;
        }
        // 高阜上的人，水再大也漫不到脚边；棚户和渡船救回多少，就少死多少。
        let shelter_frac = (self.sheltered / self.pop).clamp(0.0, 0.6);
        kill_pct *= 1.0 - shelter_frac * 0.9;
        let killed = self.pop * kill_pct;
        self.pop -= killed;
        self.dead += killed;
        let grain_before = self.grain;
        self.grain *= 1.0 - grain_loss;
        let grain_lost = grain_before - self.grain;
        self.morale = (self.morale - 14.0 - plague_add * 0.2).clamp(0.0, 100.0);
        {
            let s = &mut self.sections[i];
            s.dike = (s.dike - 1.2).max(0.6);
            s.wet = 100.0;
            s.hazard = 0.0;
        }
        self.flood = 8.0;
        self.plague = (self.plague + plague_add).clamp(0.0, 100.0);
        self.breach += 1;
        self.mouth = 0;
        self.breach_sec = i;
        let price_effect = if i == 2 {
            self.broke_east = true;
            let before = self.price;
            self.price = (self.price * 1.10).min(1.4);
            format!("东郊粮田被淹，米价约由 {before:.3} 变为 {:.3} 两／石（乘 1.10，最高 1.40）。", self.price)
        } else { String::new() };
        self.sync();
        self.water = self.water.min(self.sections[i].dike - 0.55).max(0.6);
        let head = if self.breach == 1 {
            if overtopped { "大堤漫决" } else { "大堤溃决" }
        } else {
            "堤复溃"
        };
        let tail = if overtopped {
            format!("{}，水漫过堤顶，久守不住", tail)
        } else {
            format!("{}，堤脚先冒浑水，继而塌下一线", tail)
        };
        let strategy_credit = if self.strategy == 1 { "徙民让水方略使本次伤亡额外减轻一成半。" } else { "" };
        Some((
            Msg::new(
                Kind::Big,
                format!("{}！{}，溺殁{}人，主仓冲损 {} 石，河身夺溜。{strategy_credit}{evidence}{price_effect}", head, tail, fmt_n(killed), fmt_n(grain_lost)),
            ).accounts("决口冲损仓粮", 0.0, -grain_lost, true),
            i,
        ))
    }

    pub fn apply(&mut self, d: &Delta) {
        self.silver = (self.silver + d.silver).max(0.0);
        self.grain = (self.grain + d.grain).max(0.0);
        self.morale = (self.morale + d.morale).clamp(0.0, 100.0);
        self.court = (self.court + d.court).clamp(0.0, 100.0);
        let dp = self.pop * d.pop_pct + d.pop_n;
        let before = self.pop;
        self.pop = (self.pop + dp).max(0.0);
        self.dead += (before - self.pop).max(0.0);
        self.take_departures(d.departures);
        if d.dike != 0.0 {
            for i in 0..4 {
                self.sections[i].dike = (self.sections[i].dike + d.dike).clamp(0.6, self.dike_cap());
            }
        }
        if d.wet != 0.0 {
            for i in 0..4 {
                self.sections[i].wet = (self.sections[i].wet + d.wet).clamp(0.0, 100.0);
            }
        }
        self.sync();
        self.water = (self.water + d.water).clamp(0.6, 10.0);
        self.plague = (self.plague + d.plague).clamp(0.0, 100.0);
        self.labor = (self.labor + d.labor).max(0.0);
        if d.price != 0.0 {
            self.price = (self.price + d.price).clamp(0.22, 1.45);
        }
    }

    pub fn judge(&mut self) -> Ending {
        let alive = self.pop / self.pop0;
        if self.breach >= 2 {
            return Ending {
                win: false,
                title: "城没".into(),
                rank: "下下".into(),
                tale: "河再决，县署门槛也没入水里。书吏抱着湿透的灾册撤上城墙，你让他先把点得清的人叫上来，再记哪几户还没回音。".into(),
            };
        }
        let min_fac = self.factions.iter().map(|f| f.value).fold(100.0, f64::min);
        if self.morale <= 0.5 || (min_fac < 12.0 && self.morale < 35.0) {
            let who = self.angry().name;
            return Ending {
                win: false,
                title: "民变".into(),
                rank: "下".into(),
                tale: format!(
                    "{}已不肯跟县里议事。粮册上还有数，分派的人却散了。你抱着册子坐到仓门前，等答复的人挤满了街。",
                    who
                ),
            };
        }
        if alive < 0.35 {
            return Ending {
                win: false,
                title: "城空".into(),
                rank: "下".into(),
                tale: "县里最后一遍点户，在城的人已不足开汛时的三成半。有人离县投亲，有人没能等到水退。书吏把离城和已查实的死者分开记录。".into(),
            };
        }
        if self.court < 15.0 {
            return Ending {
                win: false,
                title: "罢官".into(),
                rank: "下".into(),
                tale: format!(
                    "府衙转来撤任文书，限今日交印。你把未结的河防、赈册和钱粮交给来接手的人。交印时县册还记在城{}口。",
                    fmt_n(self.pop)
                ),
            };
        }
        let (rank, title) = if self.breach == 0 && alive >= 0.82 && self.morale >= 50.0 {
            ("上上", "完城")
        } else if alive >= 0.72 {
            ("上", "守城")
        } else if alive >= 0.55 {
            ("中", "残城")
        } else {
            ("下", "孤城")
        };
        let (rank, title) = if self.court < 30.0 && rank == "上上" {
            ("上", "守城")
        } else {
            (rank, title)
        };
        let s = match self.strategy {
            1 => "你行贾让上策，徙民让水，弃滩保人。",
            2 => "你行贾让中策，多穿漕渠，分杀水势。",
            3 => "你行贾让下策，缮完故堤，增卑倍薄。",
            _ => "你未定方略，随事应付。",
        };
        let best = self
            .factions
            .iter()
            .max_by(|a, b| a.value.partial_cmp(&b.value).unwrap_or(std::cmp::Ordering::Equal))
            .map(|f| f.name)
            .unwrap_or("农户");
        let worst = self.angry().name;
        let mut echoes = String::new();
        if self.opened_city {
            echoes.push_str("城门曾为流民开过，巷里至今还挤着外县的人。");
        }
        if self.closed_city {
            echoes.push_str("城门关过三日，此后每逢雨夜，守门卒都不愿往门洞外看。");
        }
        if self.broke_east {
            echoes.push_str("东郊的田至今仍是泽国，米价也因此高一成。");
        }
        let court_word = if self.court >= 70.0 {
            "朝中论功，你名列河臣之首。"
        } else if self.court >= 30.0 {
            "朝中对你的奏报将信将疑，赏格迟迟不下。"
        } else {
            "朝中已有人递了弹章，只等一个由头。"
        };
        Ending {
            win: true,
            title: title.into(),
            rank: rank.into(),
            tale: format!(
                "百日雨止，水落堤见。{}城中尚存{}口，约为开局人口的{:.1}%；殁者{}人，决口{}次。五方之中，{}最亲，{}最怨。{}{}{}{}",
                s,
                fmt_n(self.pop),
                alive * 100.0,
                fmt_n(self.dead),
                self.breach,
                best,
                worst,
                echoes,
                court_word,
                if self.river_shift > 0.5 {
                    "黄河已改行新道，贴城东流，此后汴州岁岁须守这道新堤。"
                } else if self.inner_only {
                    "外郭尽弃，河自城下过，内城虽存，市井已成泽畔荒滩。"
                } else {
                    ""
                },
                if self.breach == 0 {
                    "后人称此夏为『汴州安澜』，立碑于堤上。"
                } else {
                    "堤上添了几处新土，也添了几座义冢。"
                }
            ),
        }
    }

    /// 下一场汛峰。给汛情栏那张主卡用：还有几日、到时会涨到哪、以最薄一段算守不守得住。
    /// 汛期日子在 flood_load 里是定死的，师爷总能先说出个大概；塘报在手才算确报。
    pub fn crest_outlook(&self, hour: u32) -> Option<CrestOutlook> {
        self.project_crest(Some(hour))
    }

    pub fn neighbor_peak_close(&self) -> bool {
        // 邻县来信沿用既有判期，旧存档重演时保持来信的顺序和日期。
        self.project_crest(None).is_some_and(|crest| crest.days <= 5)
    }

    fn project_crest(&self, hour: Option<u32>) -> Option<CrestOutlook> {
        let planned: f64 = self.crests.iter().map(|(_, rise)| *rise).sum();
        let remaining = hour.map(|hour| {
            self.crests.iter().filter(|(at, _)| *at > hour).map(|(_, rise)| *rise).sum::<f64>()
        });
        let include_today = remaining.is_some_and(|rise| rise > 0.0)
            && (flood_load(self.day) > 0.0 || self.report > 0);
        let mut from = if hour.is_none() || include_today { self.day } else { self.day + 1 };
        let basin = (0.90 + self.basin * 0.018).clamp(0.90, 1.35);
        let load = |day| {
            if day == self.day {
                remaining.unwrap_or_else(|| flood_load(day) * self.crest_scale() * basin)
            } else {
                flood_load(day) * self.crest_scale() * basin
            }
        };
        for _ in 0..3 {
            let start = if from == self.day && include_today {
                from
            } else {
                (from..=from + 16).find(|&d| flood_load(d) > 0.0)?
            };
            let mut end = start;
            while flood_load(end + 1) > 0.0 {
                end += 1;
            }
            let mut peak = start;
            for d in start..=end {
                if load(d) > load(peak) {
                    peak = d;
                }
            }
            // 只估到峰顶：峰后水还要涨，但那一截不是玩家此刻要赌的事。
            let mut rise = 0.0;
            for d in start..=peak {
                if d > self.day {
                    rise += self.local_rain_rise() + (rain_curve(d) - 0.55).max(0.0) * 0.17;
                    if self.river_shift > 0.4 {
                        rise += 0.012;
                    }
                }
                rise += load(d);
            }
            if hour.is_none() {
                rise = (rise - planned).max(0.0);
            }
            if start > self.day || include_today || rise >= 0.03 {
                return Some(CrestOutlook {
                    days: start - self.day,
                    peak_in: peak - self.day,
                    name: flood_name(peak),
                    rise,
                    reach: self.water + rise,
                    sure: self.report > 0,
                });
            }
            from = end + 1;
        }
        None
    }
}

/// 下一场汛峰的远眺。
pub struct CrestOutlook {
    /// 还要几日开涨（0 = 今日）。
    pub days: u32,
    /// 峰顶在几日后。
    pub peak_in: u32,
    pub name: &'static str,
    /// 从眼下到预计峰顶还要涨多少（丈）。
    pub rise: f64,
    /// 届时水位（丈）。
    pub reach: f64,
    /// 塘报在手时，界面可以另报当天水头的时辰。
    pub sure: bool,
}

pub fn relief_amount(court: f64) -> (f64, f64, &'static str) {
    let (mult, note): (f64, &str) = if court >= 65.0 {
        (1.25, "部议从优")
    } else if court >= 60.0 {
        (1.0, "部议如常")
    } else {
        (0.8, "赈项折减")
    };
    ((900.0 * mult).round(), (380.0 * mult).round(), note)
}

pub fn rain_curve(day: u32) -> f64 {
    let d = day as f64;
    let base = match day {
        1..=6 => 0.42 + 0.018 * d,
        7..=18 => 0.55,
        19..=30 => 0.60,
        31..=46 => 0.70 + 0.004 * (d - 31.0),
        47..=56 => 0.60,
        57..=72 => 0.64,
        73..=88 => 0.70 + 0.003 * (d - 73.0),
        _ => (0.62 - 0.012 * (d - 89.0)).max(0.45),
    };
    base
}

/// 伏汛、秋汛的洪峰总量（丈）。这是扣掉本地雨水之后的额外来水。
pub fn flood_load(day: u32) -> f64 {
    match day {
        7 => 0.26,
        20..=24 => 0.05 + 0.025 * (day - 20) as f64,
        35..=40 => 0.055 + 0.022 * (day - 35) as f64,
        52..=58 => 0.06 + 0.024 * (day - 52) as f64,
        68..=74 => 0.07 + 0.026 * (day - 68) as f64,
        83..=89 => 0.075 + 0.028 * (day - 83) as f64,
        94..=98 => 0.05 + 0.022 * (day - 94) as f64,
        _ => 0.0,
    }
}

pub fn flood_name(day: u32) -> &'static str {
    if day < 60 { "伏汛" } else { "秋汛" }
}

/// 一日的洪峰拆成两拨：先小后大，给堤上留出换班与调料的工夫。
fn crest_plan(day: u32, basin: f64, scale: f64, rng: &mut Rng) -> Vec<(u32, f64)> {
    let mut total = flood_load(day) * scale;
    if total <= 0.0 && day != 7 && rng.chance(0.10) {
        total = rng.range(0.05, 0.12);
    }
    if total <= 0.02 {
        return Vec::new();
    }
    total *= (0.90 + basin * 0.018).clamp(0.90, 1.35);
    if total < 0.10 {
        vec![(12, total)]
    } else {
        vec![(7, total * 0.42), (16, total * 0.58)]
    }
}

pub fn fmt_n(v: f64) -> String {
    let n = v.round().max(0.0) as i64;
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn fmt_wan(v: f64) -> String {
    if v >= 10000.0 {
        format!("{:.2}万", v / 10000.0)
    } else {
        fmt_n(v)
    }
}

pub fn date_of(day: u32) -> String {
    let (month, d) = if day <= 30 {
        ("五月", day)
    } else if day <= 60 {
        ("六月", day - 30)
    } else if day <= 90 {
        ("七月", day - 60)
    } else {
        ("八月", day - 90)
    };
    format!("{}{}", month, cn_day(d))
}

pub fn cn_day(n: u32) -> String {
    const DIG: [&str; 10] = ["", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    match n {
        1..=9 => format!("初{}", DIG[n as usize]),
        10 => "初十".into(),
        11..=19 => format!("十{}", DIG[(n % 10) as usize]),
        20 => "二十".into(),
        21..=29 => format!("廿{}", DIG[(n % 10) as usize]),
        _ => format!("三十"),
    }
}

// ---------------- 政令 ----------------

pub struct OrderDef {
    pub id: &'static str,
    pub name: &'static str,
    pub silver: f64,
    pub grain: f64,
    pub labor: f64,
    pub morale: f64,
    pub fx: &'static str,
    pub fac: &'static [(&'static str, f64)],
}

#[derive(Clone, Copy)]
pub struct OrderTicket {
    pub def: &'static OrderDef,
    pub target: Option<usize>,
    silver: f64,
}

pub const ORDERS: &[OrderDef] = &[
    OrderDef { id: "dike", name: "加筑堤埽", silver: 130.0, grain: 0.0, labor: 20.0, morale: 0.0, fx: "择段，堤高 +0.40，新土藏患", fac: &[("河工", 4.0)] },
    OrderDef { id: "inspect", name: "巡堤查险", silver: 65.0, grain: 0.0, labor: 10.0, morale: 0.0, fx: "查隐患，诸段浸透 -12", fac: &[("河工", 2.0), ("农户", 1.0)] },
    OrderDef { id: "dredge", name: "束水攻沙", silver: 260.0, grain: 0.0, labor: 30.0, morale: 2.0, fx: "水位 -0.28", fac: &[("河工", -4.0), ("农户", 2.0)] },
    OrderDef { id: "canal", name: "开渠分洪", silver: 380.0, grain: 0.0, labor: 34.0, morale: 3.0, fx: "水位 -0.48", fac: &[("农户", -3.0), ("商贾", 2.0)] },
    OrderDef { id: "granary", name: "开仓平粜", silver: 0.0, grain: 1400.0, labor: 0.0, morale: 0.0, fx: "按市价售粮", fac: &[("商贾", -5.0), ("农户", 6.0), ("流民", 5.0)] },
    OrderDef { id: "porridge", name: "煮粥赈饥", silver: 90.0, grain: 800.0, labor: 18.0, morale: 0.0, fx: "民心 +11", fac: &[("流民", 9.0), ("士绅", -3.0)] },
    OrderDef { id: "medicine", name: "施药问疾", silver: 170.0, grain: 0.0, labor: 12.0, morale: 0.0, fx: "疫气 -20，民心 +3", fac: &[("流民", 5.0), ("士绅", 2.0)] },
    OrderDef { id: "bury", name: "掩骼埋胔", silver: 70.0, grain: 0.0, labor: 20.0, morale: 0.0, fx: "疫气 -12，民心 +4", fac: &[("流民", 3.0), ("士绅", 3.0)] },
    OrderDef { id: "conscript", name: "征夫护堤", silver: 0.0, grain: 0.0, labor: 0.0, morale: 8.0, fx: "夫役 +45", fac: &[("农户", -8.0), ("河工", 5.0)] },
    OrderDef { id: "buygrain", name: "邻境购粮", silver: 0.0, grain: 0.0, labor: 0.0, morale: 0.0, fx: "按市价买粮", fac: &[("商贾", 5.0), ("流民", 2.0)] },
    OrderDef { id: "buyfascines", name: "赴邻埠买秸料", silver: 240.0, grain: 0.0, labor: 0.0, morale: 0.0, fx: "买回秸料三垛，备堵口", fac: &[] },
    OrderDef { id: "levy", name: "劝分富户", silver: 0.0, grain: 0.0, labor: 0.0, morale: 4.0, fx: "银 +650，粮 +350", fac: &[("士绅", -12.0), ("农户", 3.0)] },
    OrderDef { id: "relocate", name: "迁民高阜", silver: 560.0, grain: 0.0, labor: 26.0, morale: 3.0, fx: "决口伤亡大减", fac: &[("流民", 7.0), ("士绅", -4.0), ("农户", -2.0)] },
    OrderDef { id: "sacrifice", name: "祭河神", silver: 220.0, grain: 0.0, labor: 0.0, morale: 0.0, fx: "民心 +8；河工守夜两日，隐患少长", fac: &[("农户", 5.0), ("士绅", 3.0), ("河工", 4.0)] },
    OrderDef { id: "report", name: "购塘报", silver: 60.0, grain: 0.0, labor: 0.0, morale: 0.0, fx: "三日雨情较准 · 上游水头早报", fac: &[("商贾", 2.0), ("士绅", 1.0)] },
    OrderDef { id: "relief", name: "报灾请赈", silver: 0.0, grain: 0.0, labor: 0.0, morale: 0.0, fx: "拨粮、拨银，数目按回报时的朝誉核定 · 朝誉 −9", fac: &[("农户", 4.0), ("流民", 3.0), ("士绅", -2.0)] },
    OrderDef { id: "tribute", name: "输粟助漕", silver: 0.0, grain: 900.0, labor: 0.0, morale: 3.0, fx: "办结后增加朝誉", fac: &[("士绅", 6.0), ("商贾", 2.0), ("农户", -3.0), ("流民", -4.0)] },
];

impl City {
    /// 这一步堵口要多少料、银、夫役。只看价，不管够不够。
    pub fn mouth_quote(&self) -> (u8, f64, f64, u32) {
        match self.mouth {
            0 => (2, (180.0 * self.price / 0.34).round(), Self::mouth_crew(0), 8),
            2 => (1, (85.0 * self.price / 0.34).round(), Self::mouth_crew(2), 4),
            _ => (0, 0.0, 0.0, 0),
        }
    }

    pub fn mouth_crew(stage: u8) -> f64 {
        match stage { 0 => 18.0, 2 => 10.0, _ => 0.0 }
    }

    /// 这一步堵口能不能办：料、银、夫役与时辰都要够。
    pub fn mouth_cost(&self) -> Result<(u8, f64, f64, u32), &'static str> {
        if self.breach == 0 { return Err("尚无口门"); }
        if !self.river_decided { return Err("先定河势"); }
        if self.mouth == 1 { return Err("须先巡堤验漏"); }
        if self.mouth > 2 { return Err("口门已压成"); }
        // 料价随市面走：粮贵时，秸料、绳索与人工也一齐涨。
        let (b, s, l, h) = self.mouth_quote();
        if self.ap == 0 { return Err("今日已无余力"); }
        if self.bundles < b { return Err("秸料不够，先买料"); }
        if self.silver < s || self.labor < l { return Err("银两或夫役不足"); }
        Ok((b,s,l,h))
    }

    pub fn mouth_rough(&self) -> bool {
        self.breach>0 && self.pressure(self.breach_sec) >= self.sections[self.breach_sec].dike - 0.10
    }

    pub fn start_mouth(&mut self) -> Result<(u8,u32,u32), &'static str> {
        let (b,s,l,h)=self.mouth_cost()?;
        self.bundles-=b; self.silver-=s; self.labor-=l; self.ap-=1;
        Ok((self.mouth,self.breach,h))
    }

    pub fn finish_mouth(&mut self, started: u8, breach: u32) -> Msg {
        if self.breach != breach || self.mouth != started {
            return Msg::new(Kind::Warn,"旧口的绳索拆不得了；河工先带人回高处。");
        }
        if self.mouth_rough() {
            self.mouth=0;
            return Msg::new(Kind::Warn,"水已近堤肩，缆下的埽料走失。老杜领人退出，只抢回一根绳。");
        }
        if started == 0 {
            self.mouth=1;
            return Msg::new(Kind::Info,"两岸搭上了缆。老杜把手往下探：『别收工，底下还响。』");
        }
        self.mouth=3;
        let cap = self.dike_cap();
        let sec=&mut self.sections[self.breach_sec];
        sec.wet=(sec.wet-20.0).max(0.0);
        sec.hazard=(sec.hazard-0.35).max(0.0);
        sec.dike=(sec.dike+0.22).min(cap);
        self.flood=(self.flood-3.0).max(0.0);
        self.sync();
        Msg::new(Kind::Good,"最后一层压下去，埽底没再冒泡。老杜蹲了好一会儿，才叫人把空筐收走。")
    }

    fn dike_fresh(&self, bank: usize) -> bool {
        let built_day = self.sections[bank].built_day;
        built_day > 0 && self.day.saturating_sub(built_day) <= 2
    }

    fn dike_raise(&self, bank: usize, base: f64) -> f64 {
        let height = (1.0 - 0.09 * (self.sections[bank].dike - 4.5)).clamp(0.42, 1.0);
        let mut gained = base * height;
        if self.strategy == 3 { gained *= 1.20; }
        let workers = self.fac("河工");
        if workers > 62.0 { gained *= 1.12; }
        if workers < 28.0 { gained *= 0.6; }
        else if self.civic_pressure && workers < 44.0 { gained *= 0.85; }
        if self.day < self.polity.work_slow { gained *= 0.55; }
        if self.dike_fresh(bank) { gained *= 0.60; }
        gained
    }

    fn dike_hazard_gain(&self, bank: usize) -> f64 {
        let workers = self.fac("河工");
        let mut gain: f64 = if workers < 28.0 || self.day < self.polity.work_slow { 0.12 } else { 0.075 };
        if workers > 62.0 { gain *= 0.85; }
        if self.dike_fresh(bank) { gain += 0.08; }
        if self.strategy == 3 { gain *= 0.5; }
        gain
    }

    pub fn river_order_clearance(&self, id: &str, bank: usize) -> f64 {
        let section = &self.sections[bank];
        match id {
            "inspect" => section.hazard * 0.45 * 0.75,
            "dike" => {
                let base = if self.revised_balance { 0.44 } else { 0.31 };
                let raised = self.dike_raise(bank, base).min(self.dike_cap() - section.dike);
                let next_hazard = (section.hazard + self.dike_hazard_gain(bank) * (1.0 - section.hazard)).min(0.95);
                raised - (next_hazard - section.hazard) * 0.45
            }
            "canal" => self.canal_drop(self.strategy),
            "dredge" => if self.day < self.polity.work_slow { 0.11 } else { 0.25 },
            _ => 0.0,
        }
    }

    pub fn tribute_court_gain(&self) -> f64 {
        if self.river_relief_balance { 6.0 } else { 9.0 }
    }

    pub fn buy_cost(&self) -> f64 {
        self.buy_cost_at(self.price)
    }

    pub fn buy_cost_at(&self, price: f64) -> f64 {
        // 邻境仍会随雨涨价，但祥符粮铺的短缺只部分传到邻境。
        let source_price = if self.midseason_relief && price > 0.42 {
            0.42 + (price - 0.42) * 0.72
        } else { price };
        let mut v = 2200.0 * source_price * 1.20;
        // 粮行肯帮忙，船脚与折耗都省一截。
        if self.fac("商贾") > 62.0 {
            v *= 0.90;
        }
        // 粮行独大：帮着办差，也顺手把价抬回来。
        if self.fac("商贾") > 78.0 {
            v *= 1.18;
        }
        v.round()
    }

    pub fn nightly_tax(&self, day: u32, flooded: bool, plague: f64, price: f64, stock: f64) -> f64 {
        self.tax_assessment(day, flooded, plague, price, stock).collected
    }

    pub fn tax_assessment(&self, day: u32, flooded: bool, plague: f64, price: f64, stock: f64) -> crate::accounts::TaxAssessment {
        let base = match (self.revised_balance, self.inner_only) {
            (true, true) => 46.0,
            (true, false) => 120.0,
            (false, true) => 28.0,
            (false, false) => 72.0,
        };
        let mut assessment = crate::accounts::TaxAssessment::new(base);
        let morale_factor = 0.55 + self.morale / 100.0 * 0.60;
        assessment.adjust("民心与市面", morale_factor);
        assessment.normal = assessment.collected;
        if day < self.polity.market_closed { assessment.adjust("粮行罢市", 0.45); }
        if self.fac("商贾") < 30.0 { assessment.adjust("粮行离心", 0.65); }
        else if self.fac("商贾") > 62.0 { assessment.adjust("粮行协助收税", 1.12); }
        if self.fac("士绅") > 78.0 { assessment.adjust("士绅把持征收", 0.88); }
        if flooded { assessment.adjust("街市积水", 0.4); }
        if plague > 50.0 { assessment.adjust("疫势波及市面", 0.85); }
        if self.civic_pressure { assessment.adjust("米贵缺货", 1.0 - 0.24 * self.market_hardship(price, stock)); }
        assessment
    }

    pub fn sell_gain(&self) -> f64 {
        let mut v = 1400.0 * self.price * 0.95;
        if self.fac("商贾") > 62.0 {
            v *= 1.08;
        }
        if self.fac("商贾") > 78.0 {
            v *= 0.90;
        }
        let resistance = if self.fac("商贾") < 32.0 || self.fac("士绅") < 32.0 { 0.60 } else { 1.0 };
        v.round() * resistance
    }

    pub fn conscript_yield(&self) -> u32 {
        if self.day < self.polity.work_slow || self.fac("农户") < 30.0 { 26 }
        else if self.fac("农户") > 62.0 { 55 }
        else { 45 }
    }

    pub fn levy_yield_declines(&self) -> bool { self.revised_balance }

    pub fn next_levy_yield(&self) -> (f64, f64) {
        let (silver, grain) = if self.fac("士绅") < 30.0 { (340.0, 170.0) } else { (650.0, 350.0) };
        let fatigue = if self.levy_yield_declines() {
            (1.0 - 0.18 * (f64::from(self.levy_count) + 1.0)).max(0.35)
        } else { 1.0 };
        ((silver * fatigue).round(), (grain * fatigue).round())
    }

    pub fn order_silver(&self, id: &str) -> f64 {
        self.order_silver_for_strategy(id, self.strategy)
    }

    pub fn order_silver_for_strategy(&self, id: &str, strategy: u8) -> f64 {
        match id {
            "buygrain" => self.buy_cost(),
            "buyfascines" => (240.0 * self.price / 0.34).round(),
            // 方略落在工价上：徙民让水则丁壮难集，开渠分洪则土方可就地取用。
            "dike" => {
                let mut v: f64 = match (self.revised_balance, strategy == 1) {
                    (true, true) => 136.0,
                    (true, false) => 115.0,
                    (false, true) => 154.0,
                    (false, false) => 130.0,
                };
                // 士绅肯出面，料价与匠役都好商量。
                if self.fac("士绅") > 62.0 {
                    v *= 0.85;
                }
                if self.fac("河工") > 78.0 {
                    v *= 1.12;
                }
                v.round()
            }
            "dredge" => {
                let mut v: f64 = 260.0;
                if self.fac("商贾") > 62.0 {
                    v *= 0.90;
                }
                if self.fac("河工") > 78.0 {
                    v *= 1.12;
                }
                v.round()
            }
            "canal" => {
                let mut v: f64 = if strategy == 2 { 320.0 } else { 380.0 };
                if self.fac("商贾") > 62.0 {
                    v *= 0.90;
                }
                if self.fac("河工") > 78.0 {
                    v *= 1.12;
                }
                v.round()
            }
            "inspect" if self.revised_balance => 50.0,
            _ => ORDERS.iter().find(|o| o.id == id).map(|o| o.silver).unwrap_or(0.0),
        }
    }

    pub fn canal_drop(&self, strategy: u8) -> f64 {
        let drop = if strategy == 2 { 0.66 } else if self.canal { 0.56 } else { 0.50 };
        let river_effort = if self.civic_pressure && self.fac("河工") < 44.0 { 0.85 } else { 1.0 };
        if self.day < self.polity.work_slow { drop * 0.55 } else { drop * river_effort }
    }

    pub fn relief_eligible_day(&self) -> u32 {
        self.relief_day + RELIEF_INTERVAL
    }

    pub fn can_order(&self, id: &str) -> Result<(), &'static str> {
        let o = ORDERS.iter().find(|o| o.id == id).ok_or("无此差事")?;
        if self.ap == 0 {
            return Err("今日已无余力");
        }
        if self.silver < self.order_silver(id) {
            return Err("银两不足");
        }
        if self.grain < o.grain {
            return Err("仓粮不足");
        }
        if self.labor < o.labor {
            return Err("夫役不足");
        }
        if id == "dike" && self.sections.iter().all(|s| s.dike >= self.dike_cap()) {
            return Err("堤已高极");
        }
        if id == "relocate" && self.evacuated {
            return Err("已迁");
        }
        if id == "relief" {
            if self.court < 45.0 {
                return Err("朝誉不足四十五，奏疏难达");
            }
            if self.day < self.relief_eligible_day() {
                return Err("未到请赈之期");
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn do_order(&mut self, id: &str) -> Result<Msg, &'static str> {
        let ticket = self.issue_order(id, None)?;
        Ok(self.finish_order(ticket))
    }

    /// 出发时记账，等差事办成再生效。
    pub fn issue_order(&mut self, id: &str, target: Option<usize>) -> Result<OrderTicket, &'static str> {
        self.can_order(id)?;
        if id == "dike" && target.is_none() {
            return Err("先择堤段");
        }
        if id == "dike" {
            if let Some(i) = target {
                if i >= 4 {
                    return Err("无此堤段");
                }
                if self.sections[i].dike >= self.dike_cap() - 0.01 {
                    return Err("此段堤已高极");
                }
            }
        }
        let o = ORDERS.iter().find(|o| o.id == id).unwrap();
        let silver = self.order_silver(id);
        self.ap -= 1;
        self.silver -= silver;
        self.grain -= o.grain;
        self.labor -= o.labor;
        self.morale -= o.morale;
        Ok(OrderTicket { def: o, target, silver })
    }

    pub fn finish_order(&mut self, ticket: OrderTicket) -> Msg {
        let OrderTicket { def: o, silver, target } = ticket;
        let id = o.id;
        let mut msg = match id {
            "dike" => {
                let i = target.unwrap_or(0).min(3);
                let (low, high) = if self.revised_balance { (0.44, 0.58) } else { (0.31, 0.41) };
                let roll = self.rng.range(low, high);
                let gained = self.dike_raise(i, roll);
                let slack = self.fac("河工") < 28.0;
                let thin_crew = !slack && self.civic_pressure && self.fac("河工") < 44.0;
                let slow = self.day < self.polity.work_slow;
                let fresh = self.dike_fresh(i);
                let cap = self.dike_cap();
                let hz_gain = self.dike_hazard_gain(i);
                let s = &mut self.sections[i];
                s.dike = (s.dike + gained).min(cap);
                s.wet = (s.wet - 4.0).max(0.0);
                // 新土未实：赶筑的堤，脚下反藏着暗患。
                s.hazard = (s.hazard + hz_gain * (1.0 - s.hazard)).min(0.95);
                s.built_day = self.day;
                self.sync();
                if fresh {
                    Msg::new(
                        Kind::Warn,
                        format!("{}的土还没夯实就又压了一层。堤高{:.2}丈，堤脚渗水更急，须先巡一遍。", SEC_NAMES[i], self.sections[i].dike),
                    )
                } else if slack || slow {
                    Msg::new(
                        Kind::Warn,
                        format!("应役者出工不出力。勉强增筑{}，堤高{:.2}丈，新土未实，脚下已见渗痕。", SEC_NAMES[i], self.sections[i].dike),
                    )
                } else if thin_crew {
                    Msg::new(Kind::Warn, format!("{}应役的人手不足，议定的加高少做约一成半，现堤高{:.2}丈。", SEC_NAMES[i], self.sections[i].dike))
                } else {
                    Msg::new(Kind::Good, format!("调夫增筑{}，堤高{:.2}丈。新土压旧土，须防堤根渗水。", SEC_NAMES[i], self.sections[i].dike))
                }
            }
            "inspect" => {
                self.last_inspect = self.day;
                let mut found = Vec::new();
                for i in 0..4 {
                    let s = &mut self.sections[i];
                    if s.hazard > 0.2 {
                        found.push(SEC_NAMES[i]);
                    }
                    // 巡一遍只能挑出大半暗患；新土未实，过几日还得再看。
                    s.hazard *= 0.25;
                    s.wet = (s.wet - 12.0).max(0.0);
                }
                self.sync();
                self.morale = (self.morale + 1.0).clamp(0.0, 100.0);
                if self.breach>0 && self.mouth==1 {
                    if self.mouth_rough() {
                        self.mouth=0;
                        return Msg::new(Kind::Warn,"堤下起了急溜，新挂的缆被拖偏。老杜让人先收工具，等水缓一缓。");
                    }
                    self.mouth=2;
                    return Msg::new(Kind::Good,"巡到第三道埽，摸出一处漏眼。拿木签插着，留待压实。");
                }
                if found.is_empty() {
                    Msg::new(Kind::Good, "沿堤巡毕，诸段无大碍，排去积水，堤身稍干。")
                } else {
                    Msg::new(Kind::Good, format!("巡堤查得{}有管涌暗裂，就地填塞，诸段浸透皆减。", found.join("、")))
                }
            }
            "dredge" => {
                let slow = self.day < self.polity.work_slow;
                self.water -= if slow { 0.14 } else { 0.28 };
                for s in self.sections.iter_mut() {
                    s.dike = (s.dike - 0.03).max(0.6);
                }
                self.sync();
                if slow {
                    Msg::new(Kind::Warn, "河工磨着洋工，浚河的泥只挑了一半。水位退得有限。")
                } else {
                    Msg::new(Kind::Good, "浚河束水，以水攻沙，河床下刷，水位退去两尺余。")
                }
            }
            "canal" => {
                let slow = self.day < self.polity.work_slow;
                let drop = self.canal_drop(self.strategy);
                self.water -= drop;
                self.plague += 2.0;
                // 渠水淹田，来年口粮与市价都要跟着紧。
                self.price = (self.price * if self.strategy == 2 { 1.02 } else { 1.01 }).min(1.4);
                Msg::new(Kind::Warn, format!("开渠引水入洼地，水位减{:.1}尺，然城外禾田尽没，米价又浮了一线。{}", drop * 10.0, if slow || (self.civic_pressure && self.fac("河工") < 44.0) { "河工出力不足，渠口开得窄。" } else { "" }))
            }
            "granary" => {
                self.sold_count += 1;
                self.last_granary = self.day;
                let scarcity = ((self.price - 0.34) * 45.0).clamp(0.0, 12.0);
                let squeezed = self.fac("商贾") < 32.0 || self.fac("士绅") < 32.0;
                let gain = self.sell_gain();
                self.silver += gain;
                self.price = (self.price * if squeezed { 0.96 } else { 0.90 }).max(0.22);
                let stock_note = if self.midseason_relief {
                    self.market_stock = (self.market_stock + 5.0).min(10.0);
                    self.market_shortage_nights = 0;
                    self.market_crowd_reported = false;
                    "粮入市面，断供的铺面有了周转。"
                } else { "" };
                self.morale = (self.morale + (6.0 + scarcity) * if squeezed { 0.6 } else { 1.0 }).clamp(0.0, 100.0);
                Msg::new(Kind::Good, format!(
                    "开常平仓平粜千四百石，得银{:.0}两，市价应声回落。{}{}{}",
                    gain,
                    if scarcity >= 6.0 { "排队的人散时，有人朝衙门拱了拱手。" } else { "" },
                    if squeezed { "粮行串通压价，粜粮所得少了一截。" } else { "" },
                    stock_note
                ))
            }
            "porridge" => {
                self.record_porridge();
                let cold = self.fac("流民") < 30.0;
                self.morale = (self.morale + if cold { 5.0 } else { 11.0 }).clamp(0.0, 100.0);
                self.plague += if cold { 6.0 } else { 3.0 };
                if cold {
                    Msg::new(Kind::Warn, "粥棚开了，来的人却推推搡搡，说县里分得不公。饥者得食，怨气没散。")
                } else {
                    Msg::new(Kind::Good, "设粥厂于四门，饥者得食，士气稍振。")
                }
            }
            "medicine" => {
                self.plague = (self.plague - 20.0).max(0.0);
                self.morale = (self.morale + 3.0).clamp(0.0, 100.0);
                if self.midseason_relief {
                    let treated = self.clinic_waiting.min(CLINIC_EXTRA_CARE);
                    self.clinic_waiting -= treated;
                    Msg::new(Kind::Good, format!("延医施药，加诊 {treated} 人，尚有 {} 人等候。疫气稍敛，积水和拥挤仍要查。", self.clinic_waiting))
                } else { Msg::new(Kind::Good, "延医施药，病坊收治，疫气稍敛。") }
            }
            "bury" => {
                self.plague = (self.plague - 12.0).max(0.0);
                self.morale = (self.morale + 4.0).clamp(0.0, 100.0);
                Msg::new(Kind::Good, "掩骼埋胔，秽气渐消，人心稍安。")
            }
            "conscript" => {
                self.draft_count += 1;
                self.last_conscript = self.day;
                let people = self.conscript_yield();
                self.labor += f64::from(people);
                let report = match people {
                    26 => "鸣锣征夫，来的多是老弱；王里正站在一旁，不点数。只添了二十六人。",
                    55 => "鸣锣征夫，各村按册出人，堤上多了五十五人。王里正只说了一句：『秋后别再点了。』",
                    _ => "鸣锣征夫，闾巷怨声，然堤上多了四十五人。",
                };
                Msg::new(Kind::Warn, report)
            }
            "buygrain" => {
                self.grain += 2200.0;
                self.price = (self.price * if self.midseason_relief { 1.02 } else { 1.06 }).min(1.4);
                let note = if self.midseason_relief { "粮先入主仓。要补粮铺，还得调粮平粜。" } else { "" };
                Msg::new(Kind::Good, format!("遣人籴粮于邻境，得二千二百石，用银{:.0}两。{note}", silver))
            }
            "buyfascines" => {
                self.bundles = self.bundles.saturating_add(3);
                Msg::new(Kind::Good,"料船卸下三垛秸料。库吏挨着捆绳摸过，才盖了印。")
            }
            "levy" => {
                let (s, g) = self.next_levy_yield();
                self.levy_count += 1;
                let stingy = self.fac("士绅") < 30.0;
                self.silver += s;
                self.grain += g;
                if stingy {
                    Msg::new(Kind::Warn, format!("富户哭穷，只肯拿出银{:.0}两、粮{:.0}石。沈敬之的门房说主人不在家。", s, g))
                } else {
                    Msg::new(Kind::Warn, format!("劝分富户，得银{:.0}两、粮{:.0}石，富室侧目。", s, g))
                }
            }
            "relocate" => {
                let moved = (self.pop * 0.10).round();
                self.sheltered = (self.sheltered + moved).min(self.pop);
                self.evacuated = true;
                Msg::new(Kind::Good, format!(
                    "老弱{}口先上高阜，立棚分粟。先迁人能减轻决口伤亡，棚里挤了还要照料。",
                    fmt_n(moved)
                ))
            }
            "sacrifice" => {
                self.morale = (self.morale + 8.0).clamp(0.0, 100.0);
                self.bless = 2;
                Msg::new(Kind::Info, "沉牲祭河，钟鼓彻夜。祭毕分胙，河工领了酒肉，往后两夜巡堤的人多了两班。")
            }
            "report" => {
                self.fresh_report();
                Msg::new(Kind::Good, "遣快马探上游雨情，得塘报三纸：三日雨情较准，上游水头也能早一个时辰报上堤。")
            }
            "relief" => {
                let (grain, silver, note) = relief_amount(self.court);
                self.grain += grain;
                self.silver += silver;
                self.morale = (self.morale + 2.0).clamp(0.0, 100.0);
                self.court = (self.court - 9.0).clamp(0.0, 100.0);
                self.relief_day = self.day;
                Msg::new(Kind::Good, format!(
                    "奏疏驰驿北上，朝廷拨帑银{}两、粮{}石。{}，朝誉 −9。",
                    fmt_n(silver), fmt_n(grain), note
                ))
            }
            "tribute" => {
                let counted = self.tribute_court_gain();
                self.court = (self.court + counted).clamp(0.0, 100.0);
                Msg::new(Kind::Warn, format!("九百石漕粮装上北去的船。漕务回文记朝誉 +{counted:.0}，以一百点为上限。"))
            }
            _ => Msg::new(Kind::Info, "。" ),
        };
        for (name, d) in o.fac {
            self.shift_fac(name, *d);
        }
        if id == "conscript" && self.draft_count >= 2 {
            msg.text.push_str(&self.conscription_outlook());
        }
        if id == "levy" {
            self.mark("ev_levied", 3);
        }
        if id == "granary" {
            self.mark("ev_sold_high", 2);
        }
        match (self.strategy, id) {
            (1, "dike") => msg.text.push_str(&format!("本差银 {} 两，按发令时的工价支用。", fmt_n(silver))),
            (2, "canal") => msg.text.push_str("本次按开渠分洪方略施工，渠口能多分走一股水。"),
            (3, "dike") => msg.text.push_str("河工按缮完故堤的做法夯土。这一法可多加高一些，也少添新土隐患。"),
            _ => {}
        }
        msg
    }
}
