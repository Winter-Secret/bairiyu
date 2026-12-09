//! 事件的现场图、账面读数和办结回执。

use crate::events::EventDef;
use crate::game::{fmt_n, Bulletin, City, Kind, Msg, SEC_NAMES};

#[derive(Clone, Copy)]
pub enum Subject { River, Wall, Boat, Relief, Grain, Health, Papers, Market, Field, Guard, Stakes, Gate }

use Subject::*;

impl Subject {
    fn art(self) -> &'static str {
        match self {
            River => "river", Boat => "boat", Relief => "relief", Grain => "grain",
            Health => "health", Papers => "papers", Market => "market", Field => "field", Guard => "guard",
            Stakes => "stakes", Gate => "gate", Wall => "westwall",
        }
    }

    fn measures(self, city: &City, bank: Option<usize>) -> [(&'static str, String, &'static str, f64); 3] {
        let daily = city.daily_grain_need();
        let days = if daily > 0.0 { city.grain / daily } else { 0.0 };
        let funds = ("县库余银", fmt_n(city.silver), "两", city.silver / 6000.0);
        let food = ("仓粮可支", format!("{days:.1}"), "日", days / 30.0);
        let rice = ("当日米价", format!("{:.2}", city.price), "两 / 石", city.price / 1.4);
        let labor = ("可调夫役", fmt_n(city.labor), "人", city.labor / 100.0);
        let morale = ("民心", fmt_n(city.morale), "/ 100", city.morale / 100.0);
        let plague = ("疫气", fmt_n(city.plague), "/ 100", city.plague / 100.0);
        let people = ("已安置", fmt_n(city.sheltered), "人", city.sheltered / city.pop.max(1.0));
        let water = ("河水位", format!("{:.2}", city.water), "丈", city.water / 10.0);
        match self {
            River | Stakes | Wall => {
                let bank = bank.unwrap_or_else(|| city.critical_bank());
                let margin = city.bank_clearance(bank) * 10.0;
                [water, (SEC_NAMES[bank], format!("{margin:+.1}"), "尺 · 距堤顶", margin / 40.0), labor]
            }
            Boat | Gate => [water, ("在库秸料", city.bundles.to_string(), "垛", city.bundles as f64 / 8.0), people],
            Relief => [people, food, morale],
            Grain => [("在仓粮", fmt_n(city.grain), "石", city.grain / 32000.0), food, rice],
            Health => [plague, people, food],
            Papers => [funds, ("朝誉", fmt_n(city.court), "/ 100", city.court / 100.0), labor],
            Market => [rice, food, morale],
            Field => [water, labor, food],
            Guard => [labor, funds, morale],
        }
    }
}

#[derive(Clone, Copy)]
pub struct Plate(pub Subject, pub &'static str);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity { Urgent, Important, Routine }

impl Severity {
    pub fn stamp(self) -> String {
        let (grade, label, hint) = match self {
            Self::Urgent => ("urgent", "急件", "正在出险或临近处置时限"),
            Self::Important => ("important", "要件", "涉及重要调度、查核或交接"),
            Self::Routine => ("routine", "常件", "日常来报，按当前人手安排"),
        };
        format!("<span class=\"case-seal\" data-severity=\"{grade}\" title=\"{hint}\">{label}</span>")
    }
}

pub fn case_severity(id: usize, hours_left: u32) -> Severity {
    use Severity::*;
    if hours_left <= 8 { return Urgent; }
    match id {
        3 | 5 | 6 | 20 | 21 => Urgent,
        1 | 2 | 4 | 11 | 14 | 16 | 17 | 18 | 19 | 22 | 24 | 27 | 29 | 30 | 31 | 32 | 34 => Important,
        _ => Routine,
    }
}

pub fn event_severity(id: &str) -> Severity {
    use Severity::*;
    match id {
        "peak1" | "peak2" | "piping" | "crack" | "river" | "plague" | "well" | "mutiny"
        | "xiangfu_gate" | "ev_gate_cry" | "ev_crowded" | "refugee_mob" | "labor_strike" => Urgent,
        "opening" | "strategy_briefing" | "last" | "court_session" | "xiangfu_reports"
        | "censor" | "estimate" | "estimate_copy" | "estimate_debt" | "tickets"
        | "audit_clear" | "audit_debt" | "audit_paid" | "audit_village" | "courtcall"
        | "tax" | "riot" | "standoff_grain" | "standoff_labor" | "standoff_levy"
        | "power_gentry_refugee" | "power_merchant_farmer" | "power_labor_gentry" => Important,
        _ => Routine,
    }
}

pub fn neighbor_severity(kind: crate::neighbors::AskKind, hours_left: u32) -> Severity {
    use crate::neighbors::AskKind::*;
    if hours_left <= 8 { return Severity::Urgent; }
    match kind {
        Boat | Corvee | Refugee => Severity::Urgent,
        Grain | Haul | Complaint => Severity::Important,
        Water => Severity::Routine,
    }
}

pub fn event(id: &str) -> Plate {
    let (subject, exhibit) = match id {
        "opening" => (Stakes, "东堤脚下的护堤桩"),
        "strategy_briefing" => (River, "祥符府城与城外黄河"),
        "xiangfu_reports" => (River, "万锦滩、沁河两路水报"),
        "xiangfu_watch" => (Boat, "三更绷紧的船缆"),
        "xiangfu_verify" => (Papers, "驿差带回的探报"),
        "xiangfu_wait" => (River, "堤上留守的值夜人"),
        "xiangfu_gate" => (Gate, "柳树埠、门洞、北坡"),
        "xiangfu_names" => (Papers, "同一地名，两张禀帖"),
        "xiangfu_grain" => (Grain, "仓门外的空米袋"),
        "xiangfu_supply" => (Boat, "朱仙镇的运粮船"),
        "oldman" => (River, "老河工说起的堤与渠"),
        "refugees" => (Relief, "邻县来的候安置户"),
        "plague" => (Health, "城内病坊与药碗"),
        "tax" => (Boat, "等着装船的漕粮"),
        "courtcall" => (Papers, "未署名的京师调粮信"),
        "censor" => (Papers, "御史要看的河工文册"),
        "peak1" => (Wall, "浑水直冲西北城墙脚"),
        "riot" => (Relief, "门板背面的三个棚号"),
        "relief_queue" => (Grain, "仓门新开的一处发米点"),
        "relief_visit" => (Papers, "逐户走访的回执"),
        "relief_wait" => (Relief, "西洼没有搬走的粥锅"),
        "bandits" => (Field, "露出水面的西洼板道"),
        "return_check" => (Papers, "灾册留空的归期"),
        "return_ferry" => (Boat, "返村用的船与半副桨"),
        "peak2" => (River, "秋汛贴近旧堤"),
        "last" => (Papers, "县印旁的三本交接册"),
        "piping" => (River, "堤根冒出的浑泉"),
        "crack" => (River, "湿堤上的横裂"),
        "price" => (Market, "米铺门前的涨价牌"),
        "well" => (Health, "需要查验的浑井水"),
        "corpse" => (River, "待清的河道与下游取水处"),
        "rumor" => (Market, "在市口传开的风声"),
        "mutiny" => (Guard, "守卒等着核发的饷银"),
        "wood" => (Boat, "顺水漂来的大木"),
        "mold" => (Grain, "仓里受潮发霉的米袋"),
        "doctor" => (Health, "游医带来的药箱"),
        "neighbor" => (Boat, "邻城求援的来路"),
        "locust" => (Field, "虫害逼近的田畦"),
        "song" => (Market, "街巷里传开的童谣"),
        "merchant" => (Grain, "掌柜案上的粮价与买粮账"),
        "river" => (River, "口门、旧堤与新滩"),
        "gentry_close" => (Market, "富户紧闭的门户"),
        "farmer_flee" => (Field, "无人照料的田与空屋"),
        "merchant_gouge" => (Market, "一日数改的米价牌"),
        "refugee_mob" => (Relief, "城门粥棚前聚起的人"),
        "labor_strike" => (River, "无人接班的堤与锹"),
        "ev_crowded" => (Relief, "挤满的安置棚"),
        "ev_gate_cry" => (Gate, "断路后仍有人候船的南门"),
        "ev_farm_widow" => (Field, "只剩妇人撑持的田"),
        "ev_new_river" => (River, "新筑堤上未压实的土"),
        "ev_bribe" => (Papers, "程仪牵出的账目"),
        "ev_levied" => (Market, "摊派后关上的铺门"),
        "ev_sold_high" => (Grain, "运出城门的米袋"),
        "standoff_grain" => (Relief, "沈府仓门对面的粥棚"),
        "standoff_labor" => (River, "两班人争着要的柳料"),
        "standoff_levy" => (Papers, "还没干墨的加派单"),
        "ev_favor_debt" => (Papers, "秋汛后拿回衙门的旧账"),
        "court_session" => (Papers, "同一张桌上的五把算盘"),
        "power_gentry_refugee" => (Relief, "同一段街面的棚户与士绅"),
        "power_merchant_farmer" => (Market, "米行门口没卸套的粮车"),
        "power_labor_gentry" => (River, "沈府门前淋湿的河工欠条"),
        "ask_laodu" => (Stakes, "东堤脚下未入册的桩"),
        "ask_qian" => (Boat, "到岸才验得实的粮"),
        "ask_ye" => (Relief, "队尾之外还有人"),
        "ask_wang" => (Field, "里正名册背后的乡户"),
        "ask_tang" => (Papers, "户房灯下的地号"),
        "ask_he" => (Field, "西南新沟与沿途田地"),
        "ask_fan" => (Boat, "待装砖石的重料船"),
        "ask_zhao" => (Market, "四街各自的铺号牌"),
        "ask_zheng" => (River, "城门涵洞与水头"),
        "ask_shen" => (Papers, "沈府先行应承的一户"),
        "estimate" => (Papers, "缺一笔用银的退估"),
        "estimate_copy" => (Papers, "工估旁的木行实价"),
        "estimate_debt" => (Papers, "欠单背面的六个指印"),
        "estimate_village" => (River, "村人自己抬上堤的料"),
        "tickets" => (Papers, "两联赈票中的空白栏"),
        "tickets_join" => (Relief, "原籍和借住地分开的灾户"),
        "tickets_provisional" => (Papers, "补单上写满的暂给栏"),
        "tickets_missing" => (Grain, "闭仓以后还没领到粮的一列"),
        "shared_ferry" => (Boat, "粮与人共等的一只舟"),
        "ferry_names" => (Boat, "返航名单上添的姓"),
        "ferry_food" => (Grain, "先到仓的米与尚未到岸的人"),
        "ferry_lantern" => (Relief, "借宿处自排的守夜班"),
        "kitchens" => (Relief, "断路另一头的热粥锅"),
        "kitchen_sides" => (Relief, "西洼门槛边留下的一碗"),
        "kitchen_rice" => (Grain, "有米无锅的冷灶"),
        "kitchen_queue" => (Relief, "敲过两遍锣还空着的碗"),
        "village_bank" => (Field, "城西乡民自守的民埝"),
        "bank_roster" => (River, "两班点名册上的一把锹"),
        "bank_keys" => (Relief, "临住棚里带来的旧钥匙"),
        "bank_absent" => (River, "官堤上没接上的一班"),
        "clinic" => (Health, "灶边等诊的病人"),
        "clinic_visit" => (Health, "病后能自己端起的碗"),
        "clinic_line" => (Health, "药棚后面的另一扇门"),
        "clinic_neighbours" => (Health, "邻人送不来的第四碗"),
        "audit_clear" => (Papers, "能对上的三张工纸"),
        "audit_debt" => (Papers, "盖印的借单与未领工钱"),
        "audit_paid" => (Papers, "分开核对的借单与收条"),
        "audit_village" => (River, "已修的埝与搁着的桥"),
        "review" => (Field, "灾册留下的田名与空户栏"),
        "review_reopen" => (Papers, "分列查验的两页批回"),
        "review_check" => (Papers, "尚对不齐的旧住址"),
        "review_meals" => (Field, "领赈过后仍待安排的地"),
        "review_wait" => (Field, "清册红线以外的住处"),
        "restart_land" => (Field, "工牌和还空着的两只篮"),
        "restart_wages" => (Grain, "散工手上添满的粮篮"),
        "restart_seed" => (Field, "锄头试过、已能下种的地"),
        "restart_wait" => (Papers, "灯下两张无人来取的牌"),
        _ => (Papers, ""),
    };
    Plate(subject, exhibit)
}

pub fn case(id: usize, exhibit: &'static str) -> Plate {
    let subject = match id {
        1 => Stakes,
        5 => Wall,
        4 | 10 | 24 | 29 | 31 => River,
        3 => Gate,
        6 | 9 | 19 | 20 | 21 | 22 => Boat,
        12 | 13 | 14 | 16 | 17 | 23 => Relief,
        15 | 18 | 26 => Health,
        7 | 8 | 11 | 25 => Market,
        27 | 28 | 33 => Field,
        _ => Papers,
    };
    let caption = if id == 9 { "等待靠岸卸粮的船" } else { exhibit };
    Plate(subject, caption)
}

pub fn picture(plate: Plate) -> String {
    let (exhibit, label) = match plate.0 {
        Wall => ("浑水直冲西北城墙脚", "据奏档绘景"),
        _ => (plate.1, "绘景"),
    };
    format!(
        "<figure class=\"folio-plate\" data-art=\"{}\"><div class=\"folio-landscape\" role=\"img\" aria-label=\"{exhibit} · {label}\"></div><figcaption><small>{label}</small>{exhibit}</figcaption></figure>",
        plate.0.art()
    )
}

pub fn map_thumbnail(topic: &str) -> String {
    match topic {
        "gate" | "names" | "floodtrace" | "supply" | "westwall" | "westlow" =>
            format!("<county-map-preview data-topic=\"{topic}\" aria-hidden=\"true\"></county-map-preview>"),
        _ => "<img src=\"./assets/atlas/xiangfu.webp\" alt=\"\">".to_string(),
    }
}

pub fn situation(plate: Plate, city: &City) -> String {
    situation_on_bank(plate, city, None)
}

pub fn situation_on_bank(plate: Plate, city: &City, bank: Option<usize>) -> String {
    let mut tiles = String::from("<dl class=\"folio-stats\" aria-label=\"本局此刻\">");
    for (name, value, unit, scale) in plate.0.measures(city, bank) {
        tiles.push_str(&format!(
            "<div><dt>{name}</dt><dd>{value} <small>{unit}</small></dd><span aria-hidden=\"true\" class=\"folio-meter\" style=\"--amount:{:.1}%\"></span></div>",
            scale.clamp(0.0, 1.0) * 100.0
        ));
    }
    tiles.push_str("</dl>");
    tiles
}

#[derive(Clone, Copy)]
pub struct Snapshot([f64; 17]);

impl Snapshot {
    pub fn take(city: &City) -> Self {
        Self([
            city.silver, city.grain, city.labor, city.sheltered, city.pop, city.dead,
            city.water, city.price, city.morale, city.court, city.plague,
            f64::from(city.bundles), city.sections[0].dike, city.sections[1].dike,
            city.sections[2].dike, city.sections[3].dike,
            city.departed,
        ])
    }

    pub fn changes(self, city: &City) -> Vec<(&'static str, String)> {
        const LABELS: [(&str, &str, f64); 17] = [
            ("银", "两", 1.0), ("粮", "石", 1.0), ("夫役", "人", 1.0),
            ("已安置", "人", 1.0), ("在城人口", "人", 1.0), ("殁", "人", 1.0),
            ("水位", "丈", 100.0), ("米价", "两 / 石", 100.0), ("民心", "点", 1.0),
            ("朝誉", "点", 1.0), ("疫气", "点", 1.0),
            ("秸料", "垛", 1.0), ("西堤高", "丈", 100.0), ("北堤高", "丈", 100.0),
            ("东堤高", "丈", 100.0), ("南堤高", "丈", 100.0),
            ("累计迁出", "人", 1.0),
        ];
        Self::take(city).0.into_iter().zip(self.0).zip(LABELS)
            .filter_map(|((after, before), (label, unit, scale))| {
                let steps = ((after - before) * scale).round();
                if steps == 0.0 { return None; }
                let sign = if steps > 0.0 { "+" } else { "−" };
                let amount = steps.abs() / scale;
                let value = if scale == 1.0 { fmt_n(amount) } else { format!("{amount:.2}") };
                Some((label, format!("{sign}{value} {unit}")))
            }).collect()
    }
}

pub struct Receipt {
    pub title: &'static str,
    pub plate: Plate,
    pub time: u32,
    pub decision: Option<&'static str>,
    pub status: &'static str,
    pub note: String,
    pub changes: Vec<(&'static str, String)>,
    pub dispatched: Option<(u32, Vec<(&'static str, String)>)>,
    pub source: &'static str,
    pub case_id: Option<usize>,
}

impl Receipt {
    pub fn event(ev: &EventDef, time: u32, choice: usize, status: &'static str, note: &Msg,
        changes: Vec<(&'static str, String)>) -> Self {
        let decision = ev.opts.get(choice).map_or("批个「缓」", |opt| opt.label);
        Self {
            title: ev.title, plate: event(ev.id), time, decision: Some(decision), status,
            note: note.text.clone(), changes, dispatched: None, source: ev.source, case_id: None,
        }
    }

    pub fn bulletin(note: &Msg, time: u32) -> Option<Self> {
        let (topic, title) = note.bulletin?;
        let subject = match topic {
            Bulletin::River => River, Bulletin::Boat => Boat, Bulletin::Relief => Relief,
            Bulletin::Grain => Grain, Bulletin::Health => Health, Bulletin::Papers => Papers,
            Bulletin::Market => Market, Bulletin::Field => Field,
        };
        let status = if matches!(note.kind, Kind::Big | Kind::Bad) { "急报" } else { "来报" };
        Some(Self {
            title, plate: Plate(subject, title), time, decision: None, status,
            note: note.text.clone(), changes: Vec::new(), dispatched: None, source: "", case_id: None,
        })
    }
}

pub fn result_tiles(changes: &[(&str, String)]) -> String {
    if changes.is_empty() { return String::new(); }
    let mut tiles = String::from("<dl class=\"folio-stats folio-changes\" aria-label=\"这一回合的实际变动\">");
    for (label, change) in changes {
        tiles.push_str(&format!("<div><dt>{label}</dt><dd>{change}</dd></div>"));
    }
    tiles.push_str("</dl>");
    tiles
}

pub fn receipt(item: &Receipt, current: bool, index: usize, evidence: &str) -> String {
    let day = item.time / 24 + 1;
    let hour = item.time % 24;
    let choice = item.decision.map_or(String::new(), |choice| format!("<p class=\"folio-ruling\">批示 · {choice}</p>"));
    let issue = item.dispatched.as_ref().map_or(String::new(), |(time, costs)| {
        format!("<p class=\"folio-ruling\">发差 · 第 {} 日 {:02}:00</p>{}",
            time / 24 + 1, time % 24, result_tiles(costs))
    });
    let source = if item.source.is_empty() { String::new() } else {
        format!("<p class=\"folio-source\">{}</p>", item.source)
    };
    format!(
        "<details class=\"folio-receipt\" id=\"folio-entry-{index}\"{}><summary><time>第 {day} 日 · {hour:02}:00</time><strong>{}</strong><em>{}</em></summary><section>{}{choice}{issue}<p>{}</p>{}{source}{evidence}</section></details>",
        if current { " open" } else { "" }, item.title, item.status, picture(item.plate),
        item.note, result_tiles(&item.changes),
    )
}

pub fn gate_receipt(op: &crate::gate::Operation, time: u32) -> Receipt {
    let pending = 18u32.saturating_sub(op.saved);
    Receipt {
        title: "南门抢险", plate: event("xiangfu_gate"), time, decision: None,
        status: "结报", note: op.door_note().into(),
        changes: vec![("转移到北坡", format!("{} 人", op.saved)), ("仍在埠头", format!("{pending} 人")),
            ("门洞", if op.bricks { "已堵".into() } else { "未堵".into() })],
        dispatched: None, source: "", case_id: None,
    }
}

pub fn neighbor(kind: crate::neighbors::AskKind) -> Plate {
    use crate::neighbors::AskKind;
    match kind {
        AskKind::Water => Plate(Papers, "陈留下游求抄一份水报"),
        AskKind::Boat => Plate(Boat, "陈留闸上等着更换的绞关索"),
        AskKind::Corvee => Plate(River, "封丘北堤求借夫役和秸料"),
        AskKind::Grain => Plate(Grain, "封丘堤工等着送来的口粮"),
        AskKind::Refugee => Plate(Relief, "中牟托付的候渡灾户"),
        AskKind::Haul => Plate(Field, "中牟等夫役挖通的排水沟"),
        AskKind::Complaint => Plate(Papers, "具禀抚台的责问公文"),
    }
}

pub fn river_neighbor(kind: crate::neighbors::AskKind) -> Plate {
    use crate::neighbors::AskKind::*;
    let subject = match kind {
        Water | Complaint => Papers, Boat => Subject::Boat, Corvee => River, Grain => Subject::Grain,
        Refugee => Relief, Haul => Field,
    };
    let title = crate::neighbor_cases::get(kind).map_or("邻县来函", |event| event.title);
    Plate(subject, title)
}

pub fn neighbor_receipt(index: usize, plate: Plate, time: u32, decision: &'static str, note: &Msg,
    changes: Vec<(&'static str, String)>) -> Receipt {
    let titles = ["陈留覆函", "封丘覆函", "中牟覆函"];
    Receipt {
        title: titles[index], plate, time, decision: Some(decision),
        status: "已覆", note: note.text.clone(), changes, dispatched: None, source: "", case_id: None,
    }
}
