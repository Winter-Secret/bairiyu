//! 邻县往来：陈留、封丘、中牟各有脾性，信一年到头不断。
//!
//! 往来都落在具体东西上：一份水报、八个熟手、一垛秸、七百石粮、一千二百口人。
//! 关系不是分数条，是下一次对方愿不愿意先垫、愿不愿意在抚台面前替你说话。
//! 朝誉也不凭空涨落：本县账目之外，每十日按三县评语合计一次。

use crate::game::{Bulletin, City, Delta, Kind, Msg, DAYS};
use crate::neighbor_cases;
use crate::watch::{Lane, Watch, Work};

pub const COUNT: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AskKind {
    /// 陈留（下游）：求抄一份上游水报。
    Water,
    /// 陈留：闸上绞关索断了，求熟手与银。
    Boat,
    /// 封丘（北岸）：堤薄，求夫与料。
    Corvee,
    /// 封丘：堤工断粮，求借粮。
    Grain,
    /// 中牟（西邻）：把过境流民往祥符送。
    Refugee,
    /// 中牟：挖排水沟，求夫。
    Haul,
    /// 关系不佳：具禀责问，要你当场答话。
    Complaint,
}

#[derive(Clone, Copy)]
pub struct Ask {
    pub kind: AskKind,
    pub due: u32,
}

/// 对方许下的回礼。答应过才有的东西，迟到但实在。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Gift {
    Grain(u32),
    Silver(u32),
    Bundles(u8),
    Labor(u32),
}

#[derive(Clone, Copy)]
pub struct Promise {
    pub due: u32,
    pub gift: Gift,
}

#[derive(Clone)]
pub struct Neighbor {
    pub name: &'static str,
    pub seat: &'static str,
    pub officer: &'static str,
    pub relation: f64,
    pub ask: Option<Ask>,
    pub next: u32,
    pub last: &'static str,
    /// 往来次数：两家的事不重样。
    pub times: u32,
    /// 被半应过几回。对方记着账。
    pub short: u32,
    pub promise: Option<Promise>,
    pub cooperated: bool,
}

#[derive(Clone)]
pub struct Neighbors {
    pub list: [Neighbor; COUNT],
    /// 下一次抚台考语的日子：十日一结。
    pub exam_day: u32,
    pub exams: u32,
    pub historical: bool,
    pub heard: u8,
}

impl Neighbors {
    pub fn new() -> Self {
        Self {
            list: [
                Neighbor {
                    name: "陈留",
                    seat: "东邻 · 同岸下游",
                    officer: "陈留韩令",
                    relation: 54.0,
                    ask: None,
                    next: 6,
                    last: "去岁借过祥符一回闸夫。",
                    times: 0,
                    short: 0,
                    promise: None,
                    cooperated: false,
                },
                Neighbor {
                    name: "封丘",
                    seat: "北岸 · 隔河相望",
                    officer: "封丘刘丞",
                    relation: 48.0,
                    ask: None,
                    next: 2,
                    last: "春上并堤，各出一半人。",
                    times: 0,
                    short: 0,
                    promise: None,
                    cooperated: false,
                },
                Neighbor {
                    name: "中牟",
                    seat: "西邻 · 陆路最近",
                    officer: "中牟赵簿",
                    relation: 45.0,
                    ask: None,
                    next: 4,
                    last: "去年送过两棚流民到渡口。",
                    times: 0,
                    short: 0,
                    promise: None,
                    cooperated: false,
                },
            ],
            exam_day: 10,
            exams: 0,
            historical: false,
            heard: 0,
        }
    }

    pub fn enable_historical(&mut self) {
        self.historical = true;
        for (n, (place, office)) in self.list.iter_mut().zip([
            ("东邻 · 下游报灾", "陈留县署"), ("北邻 · 河厅会防", "封丘县署"),
            ("西邻 · 疏水与接应", "中牟县署"),
        ]) {
            n.seat = place;
            n.officer = office;
            n.last = "尚无本汛往来。";
        }
    }

    pub fn avg(&self) -> f64 {
        self.list.iter().map(|n| n.relation).sum::<f64>() / COUNT as f64
    }

    pub fn pending(&self) -> usize {
        self.list.iter().filter(|n| n.ask.is_some()).count()
    }

    /// 下一次抚台考语会把朝誉推多少，先算给玩家看。
    pub fn projected(&self) -> f64 {
        ((self.avg() - 50.0) * 0.1).clamp(-4.0, 4.0)
    }

    pub fn word(relation: f64) -> &'static str {
        if relation >= 68.0 { "相善" }
        else if relation >= 52.0 { "如常" }
        else if relation >= 38.0 { "疏远" }
        else { "失和" }
    }
}

/// 两家轮着来事，不重样。
pub fn ask_for(i: usize, times: u32) -> AskKind {
    match (i, times % 2) {
        (0, 0) => AskKind::Water,
        (0, _) => AskKind::Boat,
        (1, 0) => AskKind::Corvee,
        (1, _) => AskKind::Grain,
        (2, 0) => AskKind::Refugee,
        _ => AskKind::Haul,
    }
}

pub fn county_word(i: usize) -> &'static str {
    match i { 0 => "陈留", 1 => "封丘", _ => "中牟" }
}

/// 来信里的一句话：要什么、为什么，说在明处。
pub fn ask_text(kind: AskKind) -> &'static str {
    match kind {
        AskKind::Water => "上游的水，祥符先看见。求抄一份三日水报，今夜快马送来，陈留好照着加人。",
        AskKind::Boat => "闸上的绞关索断了，差役使不上劲。求借八个熟手，带四十两银来换索。",
        AskKind::Corvee => "北岸的堤比南岸矮半尺。求借十二个夫、一垛秸料，替我们压三夜。",
        AskKind::Grain => "堤工吃不上干饭，人跑了一半。求借七百石，秋后连本还。",
        AskKind::Refugee => "西来的一千二百口堵在城外，路近粮少。求祥符接应，我们送到渡口。",
        AskKind::Haul => "要挖一条排水沟，自家的人手不够。求借十个夫，干两天。",
        AskKind::Complaint => "具禀抚台，请祥符当面回话。",
    }
}

pub fn complain_text(i: usize) -> &'static str {
    match i {
        0 => "祥符报水迟了一日，下游没来得及加人。韩令把这句写进了公文。",
        1 => "祥符把秸料价抬到北岸买不起。刘丞问：同一条河，为何两样价。",
        _ => "祥符把过境流民往西赶，路上又倒了几口。赵簿请抚台定个章程。",
    }
}

/// 全应要拿出去什么、换回什么，写在按钮旁边。
pub fn full_text(kind: AskKind) -> &'static str {
    match kind {
        AskKind::Water => "全应：银 60 · 朝誉 +2 · 关系 +8 · 八日后还粮 350 石",
        AskKind::Boat => "全应：夫 8、银 40 · 朝誉 +2 · 关系 +7 · 六日后回料 1 垛",
        AskKind::Corvee => "全应：夫 12、料 1 · 朝誉 +4 · 关系 +10 · 六日后回夫 10",
        AskKind::Grain => "全应：粮 700 · 朝誉 +3 · 关系 +9 · 九日后还银 300",
        AskKind::Refugee => "全应：粮 500、疫气 +4、民心 +3 · 朝誉 +3 · 关系 +8 · 十日后还粮 300",
        AskKind::Haul => "全应：夫 10 · 朝誉 +2 · 关系 +7 · 七日后还银 200",
        AskKind::Complaint => "申辩：银 120 · 朝誉 +3 · 关系 +6　认了：朝誉 −4 · 关系 −2",
    }
}

pub fn half_text(kind: AskKind) -> Option<&'static str> {
    match kind {
        AskKind::Water => Some("半应：银 30 · 朝誉 +1 · 关系 +3 · 只抄头一日，无回礼"),
        AskKind::Boat => Some("半应：夫 4、银 20 · 朝誉 +1 · 关系 +3 · 旧索凑用，无回礼"),
        AskKind::Corvee => Some("半应：夫 6 · 朝誉 +2 · 关系 +3 · 料由他们自筹，无回礼"),
        AskKind::Grain => Some("半应：粮 350 · 朝誉 +1 · 关系 +4 · 只够半月，无回礼"),
        AskKind::Refugee => Some("半应：粮 250、疫气 +2 · 朝誉 +1 · 关系 +4 · 只接六百口"),
        AskKind::Haul => Some("半应：夫 5 · 朝誉 +1 · 关系 +3 · 沟只挖一半，无回礼"),
        AskKind::Complaint => None,
    }
}

fn gift_for(kind: AskKind) -> Gift {
    match kind {
        AskKind::Water => Gift::Grain(350),
        AskKind::Boat => Gift::Bundles(1),
        AskKind::Corvee => Gift::Labor(10),
        AskKind::Grain => Gift::Silver(300),
        AskKind::Refugee => Gift::Grain(300),
        AskKind::Haul => Gift::Silver(200),
        AskKind::Complaint => Gift::Silver(0),
    }
}

fn promise_days(kind: AskKind) -> u32 {
    match kind {
        AskKind::Water => 8,
        AskKind::Boat => 6,
        AskKind::Corvee => 6,
        AskKind::Grain => 9,
        AskKind::Refugee => 10,
        AskKind::Haul => 7,
        AskKind::Complaint => 0,
    }
}

/// 回礼送到时的原话。
fn gift_words(i: usize, gift: Gift) -> String {
    let who = county_word(i);
    match gift {
        Gift::Grain(n) => format!("{who}的漕米搭便船到了：粮 +{n} 石。"),
        Gift::Silver(n) => format!("{who}把折价银解到县库：银 +{n} 两。"),
        Gift::Bundles(n) => format!("{who}从上游捎来秫秸：料 +{n} 垛。"),
        Gift::Labor(n) => format!("{who}派来{n}个河夫，替你守三日：夫 +{n}。"),
    }
}

/// 回礼还没到，先把是什么写在簿上。
pub fn gift_label(gift: Gift) -> String {
    match gift {
        Gift::Grain(n) => format!("粮 {n} 石"),
        Gift::Silver(n) => format!("银 {n} 两"),
        Gift::Bundles(n) => format!("料 {n} 垛"),
        Gift::Labor(n) => format!("夫 {n} 人"),
    }
}

fn apply_gift(city: &mut City, gift: Gift) {
    match gift {
        Gift::Grain(n) => city.apply(&Delta { grain: n as f64, ..Delta::ZERO }),
        Gift::Silver(n) => city.apply(&Delta { silver: n as f64, ..Delta::ZERO }),
        Gift::Labor(n) => city.apply(&Delta { labor: n as f64, ..Delta::ZERO }),
        Gift::Bundles(n) => { city.bundles = city.bundles.saturating_add(n); }
    }
}

fn last_full(kind: AskKind) -> &'static str {
    match kind {
        AskKind::Water => "抄去一份水报，等他们还粮。",
        AskKind::Boat => "借了八个熟手去换绞关索。",
        AskKind::Corvee => "借夫十二、料一垛，压了三夜。",
        AskKind::Grain => "借出七百石，秋后算。",
        AskKind::Refugee => "接下一千二百口，粥棚加了两锅。",
        AskKind::Haul => "借了十个夫去挖沟。",
        AskKind::Complaint => "当面申辩了一回。",
    }
}

/// 眼下拿不拿得出，给界面的灰键用。
fn costs(kind: AskKind, half: bool) -> (f64, f64, f64, u8) {
    if half {
        match kind {
            AskKind::Water => (30.0, 0.0, 0.0, 0u8),
            AskKind::Boat => (20.0, 0.0, 4.0, 0),
            AskKind::Corvee => (0.0, 0.0, 6.0, 0),
            AskKind::Grain => (0.0, 350.0, 0.0, 0),
            AskKind::Refugee => (0.0, 250.0, 0.0, 0),
            AskKind::Haul => (0.0, 0.0, 5.0, 0),
            AskKind::Complaint => (0.0, 0.0, 0.0, 0),
        }
    } else {
        match kind {
            AskKind::Water => (60.0, 0.0, 0.0, 0u8),
            AskKind::Boat => (40.0, 0.0, 8.0, 0),
            AskKind::Corvee => (0.0, 0.0, 12.0, 1),
            AskKind::Grain => (0.0, 700.0, 0.0, 0),
            AskKind::Refugee => (0.0, 500.0, 0.0, 0),
            AskKind::Haul => (0.0, 0.0, 10.0, 0),
            AskKind::Complaint => (120.0, 0.0, 0.0, 0),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Aid {
    pub county: usize,
    pub kind: AskKind,
    pub half: bool,
    pub historical: bool,
    pub known_route: bool,
}

impl Aid {
    pub fn new(city: &City, county: usize, kind: AskKind, half: bool) -> Self {
        let historical = city.neighbors.historical;
        let known_route = historical && kind == AskKind::Boat && !half
            && city.neighbors.list[county].cooperated;
        Self { county, kind, half, historical, known_route }
    }

    fn costs(self) -> (f64, f64, f64, u8) {
        self.choice().map_or_else(|| costs(self.kind, self.half), |choice|
            (choice.silver.into(), choice.grain.into(), choice.crew.into(), choice.bundles))
    }

    fn choice(self) -> Option<&'static neighbor_cases::Choice> {
        if self.historical { neighbor_cases::choice(self.kind, self.half) } else { None }
    }

    pub fn labor(self) -> f64 { self.costs().2 }

    pub fn work(self) -> Option<(Lane, u32, &'static str)> {
        if let Some(choice) = self.choice() {
            let hours = if self.known_route { choice.hours - 2 } else { choice.hours };
            return Some((choice.lane, hours, choice.label));
        }
        use Lane::{Boat, Office};
        match self.kind {
            AskKind::Boat => Some((Boat, if self.half { 4 } else { 6 }, "赴陈留修索")),
            AskKind::Corvee => Some((Boat, 6, "送夫料到封丘")),
            AskKind::Grain => Some((Boat, 6, "运粮到封丘")),
            AskKind::Refugee => Some((Boat, if self.half { 3 } else { 6 }, "接渡中牟灾户")),
            AskKind::Haul => Some((Office, if self.half { 24 } else { 48 }, "赴中牟挖沟")),
            AskKind::Water | AskKind::Complaint => None,
        }
    }
}

pub fn lack(city: &City, watch: &Watch, i: usize, half: bool) -> Option<&'static str> {
    let kind = city.neighbors.list[i].ask?.kind;
    let aid = Aid::new(city, i, kind, half);
    let (s, g, l, b) = aid.costs();
    if let Some((lane, hours, _)) = aid.work() {
        if watch.busy(lane) { return Some(if lane == Lane::Boat { "渡船另有差务" } else { "差房另有差务" }); }
        if watch.time + hours > DAYS * 24 { return Some("交接前来不及办完"); }
    }
    if city.silver < s { return Some("库银不足"); }
    if city.grain < g { return Some("仓粮不足"); }
    if city.labor < l { return Some("夫役不足"); }
    if city.bundles < b { return Some("秸料不足"); }
    None
}

pub fn send(city: &mut City, watch: &mut Watch, i: usize, half: bool) -> Result<(Msg, Option<Lane>), &'static str> {
    let Some(ask) = city.neighbors.list[i].ask else { return Err("此时没有来信") };
    if ask.kind == AskKind::Complaint { return Err("这是一封责问，得先答话"); }
    if let Some(why) = lack(city, watch, i, half) { return Err(why); }
    let aid = Aid::new(city, i, ask.kind, half);
    let (silver, grain, labor, bundles) = aid.costs();
    city.apply(&Delta { silver: -silver, grain: -grain, labor: -labor, ..Delta::ZERO });
    city.bundles -= bundles;
    let neighbor = &mut city.neighbors.list[i];
    neighbor.ask = None;
    if let Some((lane, hours, name)) = aid.work() {
        neighbor.last = "已覆函，差事尚在途中。";
        neighbor.next = DAYS + 1;
        watch.issue(lane, hours, Work::NeighborAid(aid));
        Ok((Msg::new(Kind::Info, format!("{name}，约 {hours} 小时回报。")), Some(lane)))
    } else {
        Ok((finish(city, aid), None))
    }
}

pub fn finish(city: &mut City, aid: Aid) -> Msg {
    if let Some(choice) = aid.choice() { return neighbor_cases::finish(city, aid, choice); }
    let Aid { county: i, kind, half, .. } = aid;
    let day = city.day;
    let (rel, court, reply) = if half { match kind {
        AskKind::Water => (3.0, 1.0, "只抄了头一日的水报，快马先走。陈留在回文里写：聊胜于无。"),
        AskKind::Boat => (3.0, 1.0, "派了四个熟手，索是旧的接上凑用。陈留没说什么。"),
        AskKind::Corvee => (3.0, 2.0, "只借了六个夫，料让他们自己张罗。封丘的人连夜上山割秸。"),
        AskKind::Grain => (4.0, 1.0, "借了三百五十石，够吃半月。刘丞在回文里谢了，也记了数。"),
        AskKind::Refugee => {
            city.apply(&Delta { plague: 2.0, pop_n: 600.0, ..Delta::ZERO });
            (4.0, 1.0, "只接了六百口，另一半让中牟往东带走了。")
        }
        AskKind::Haul => (3.0, 1.0, "去了五个夫，沟挖了一半，剩下的中牟自己接着干。"),
        AskKind::Complaint => unreachable!("责问属于文书回覆"),
    }} else { match kind {
        AskKind::Water => (8.0, 2.0, "快马带着水报往东去。陈留回话：秋后有事，先想着祥符。"),
        AskKind::Boat => (7.0, 2.0, "八个熟手过河把索换了。陈留的差役跟着看了一遍，说这回学着了。"),
        AskKind::Corvee => {
            city.fresh_report();
            (10.0, 4.0, "十二个夫连夜过河，一垛料随船。封丘回话：上游水头，往后先送祥符一份。")
        }
        AskKind::Grain => (9.0, 3.0, "粮船过了河。封丘的堤工今晚有干饭，刘丞说秋后连本带利还。"),
        AskKind::Refugee => {
            city.apply(&Delta {
                plague: 4.0, morale: 3.0, pop_n: 1200.0, ..Delta::ZERO
            });
            city.record_porridge();
            (8.0, 3.0, "渡船来回三趟，把人从西岸接下来。粥棚多开两口锅，城里议论不一。")
        }
        AskKind::Haul => (7.0, 2.0, "十个夫去了两天，沟挖通了。中牟的人说，往后西边的路先给祥符让。"),
        AskKind::Complaint => unreachable!("责问属于文书回覆"),
    }};
    let n = &mut city.neighbors.list[i];
    n.relation = (n.relation + rel).min(100.0);
    if half {
        n.short += 1;
        n.next = day + 6;
        n.last = "只应了一半，对方记了一笔。";
    } else {
        n.next = day + 9;
        n.last = last_full(kind);
        n.promise = Some(Promise { due: day + promise_days(kind), gift: gift_for(kind) });
    }
    city.court = (city.court + court).clamp(0.0, 100.0);
    Msg::new(if half { Kind::Warn } else { Kind::Good }, reply)
}

pub fn argue(city: &mut City, i: usize) -> Result<Msg, &'static str> {
    let Some(ask) = city.neighbors.list[i].ask else { return Err("此时没有来信") };
    if ask.kind != AskKind::Complaint { return Err("这不是责问"); }
    if city.silver < 120.0 { return Err("库银不足一百二十两"); }
    city.silver -= 120.0;
    city.court = (city.court + 3.0).clamp(0.0, 100.0);
    {
        let n = &mut city.neighbors.list[i];
        n.relation = (n.relation + 6.0).min(100.0);
        n.ask = None;
        n.next = city.day + 10;
        n.last = "当面申辩了一回，抚台没再问。";
    }
    Ok(Msg::new(Kind::Good, format!(
        "你让人把当日的汛簿、发料单都抄了一份递上去。{}没有再催。",
        county_word(i)
    )))
}

pub fn admit(city: &mut City, i: usize) -> Msg {
    let Some(ask) = city.neighbors.list[i].ask else { return Msg::new(Kind::Info, "此事已了。") };
    if ask.kind != AskKind::Complaint { return Msg::new(Kind::Info, "这不是责问。"); }
    {
        let n = &mut city.neighbors.list[i];
        n.relation = (n.relation - 2.0).max(0.0);
        n.ask = None;
        n.next = city.day + 10;
        n.last = "认了，回文上按了印。";
    }
    city.court = (city.court - 4.0).clamp(0.0, 100.0);
    Msg::new(Kind::Bad, format!("回文上只写了『办理未周』四个字。{}把这份回文附进了呈府的公事。", county_word(i)))
}

pub fn refuse(city: &mut City, i: usize, expired: bool) -> Msg {
    let ask = city.neighbors.list[i].ask;
    if city.neighbors.historical {
        let n = &mut city.neighbors.list[i];
        if n.ask.take().is_none() { return Msg::new(Kind::Info, "此事已了。"); }
        n.next = city.day + 6;
        let (friction, words) = if expired {
            (5.0, "限期内没有覆函。对方先按本县能筹到的人、船和粮行事。")
        } else { (2.0, "已说明本县腾不开。对方收函，另从府里和附近各地筹措。") };
        n.relation = (n.relation - friction).max(0.0);
        if expired { city.court = (city.court - 1.0).max(0.0); }
        n.last = words;
        return Msg::new(Kind::Warn, words);
    }
    let (pen, court, text) = match ask.map(|a| a.kind) {
        Some(AskKind::Water) => (5.0, -1.0, if expired {
            "陈留的信等到夜里，没等到回音。韩令把送信的差役叫了回去。"
        } else {
            "信退回陈留。韩令在回文上只写了『知道了』。"
        }),
        Some(AskKind::Boat) => (6.0, -2.0, if expired {
            "陈留的差役在埠口等了一天，索没等到。他们自己拿麻绳接上了。"
        } else {
            "回文说本县熟手抽不开。陈留只好去求府里的匠人。"
        }),
        Some(AskKind::Corvee) => (8.0, -3.0, if expired {
            "封丘的船在埠口空等了一夜，天亮才摇回去。刘丞把这事写进了公文。"
        } else {
            "封丘的船空着回去了。刘丞没说什么，只在公文上按了印。"
        }),
        Some(AskKind::Grain) => (8.0, -3.0, if expired {
            "封丘的粮船等到第三日，摇回去了。北岸的堤工散了一半。"
        } else {
            "粮没借。刘丞回文客气，末尾添了一句『各顾汛地』。"
        }),
        Some(AskKind::Refugee) => (6.0, -2.0, if expired {
            "中牟在渡口等到子时，把这一千二百口往东又送了一程。抚台知道了。"
        } else {
            "城门没有开。中牟的人领着流民往东去了。"
        }),
        Some(AskKind::Haul) => (5.0, -1.0, if expired {
            "中牟的沟挖到一半，人不够，停了。赵簿把工期报迟了十日。"
        } else {
            "十个夫没借。中牟回文说，西边的路往后各走各的。"
        }),
        Some(AskKind::Complaint) => (4.0, -5.0, if expired {
            "责问压了三日没有回话。抚台的批语下来了：『该县于邻封公事，殊属玩视。』"
        } else {
            "责问没答，只把文卷退了回去。邻封把这一笔记进了年终的考语。"
        }),
        None => return Msg::new(Kind::Info, "此事已了。"),
    };
    let p = if expired { pen + 2.0 } else { pen };
    let c = if expired { court - 2.0 } else { court };
    {
        let n = &mut city.neighbors.list[i];
        n.ask = None;
        n.relation = (n.relation - p).max(0.0);
        n.next = city.day + 10;
        n.last = if expired { "来信搁过夜，没有回音。" } else { "来函辞了。" };
    }
    city.court = (city.court + c).clamp(0.0, 100.0);
    if let Some(AskKind::Refugee) = ask.map(|a| a.kind) {
        city.morale = (city.morale - 2.0).clamp(0.0, 100.0);
    }
    Msg::new(Kind::Warn, text)
}

fn bulletin_for(kind: AskKind) -> Bulletin {
    match kind {
        AskKind::Water | AskKind::Complaint => Bulletin::Papers,
        AskKind::Boat => Bulletin::Boat,
        AskKind::Corvee => Bulletin::River,
        AskKind::Grain => Bulletin::Grain,
        AskKind::Refugee => Bulletin::Relief,
        AskKind::Haul => Bulletin::Field,
    }
}

fn open_case(city: &mut City, county: usize, day: u32, kind: AskKind) -> Msg {
    let case = neighbor_cases::get(kind).expect("interactive neighbor case");
    neighbor_cases::mark_heard(city, kind);
    let n = &mut city.neighbors.list[county];
    n.times += 1;
    n.ask = Some(Ask { kind, due: day + case.days });
    Msg::new(Kind::Warn, format!("{} · {}。{}", n.name, case.title, case.notice))
        .bulletin(bulletin_for(kind), "邻封来函")
}

pub fn requestable(city: &City, county: usize) -> bool {
    city.neighbors.historical && neighbor_cases::trigger(city, county, city.day, true).is_some()
}

pub fn initiate(city: &mut City, county: usize) -> Option<Msg> {
    if !city.neighbors.historical || county >= COUNT { return None; }
    let kind = neighbor_cases::trigger(city, county, city.day, true)?;
    Some(open_case(city, county, city.day, kind))
}

/// 子正一结：回礼、新信、过期、抚台考语，都在这时落地。
pub fn tick_at(city: &mut City, day: u32, receive_new: bool) -> Vec<Msg> {
    let mut notes = Vec::new();
    if city.neighbors.historical {
        for county in 0..COUNT {
            if let Some(ask) = city.neighbors.list[county].ask {
                if day >= ask.due {
                    notes.push(refuse(city, county, true).bulletin(bulletin_for(ask.kind), "邻封逾期"));
                }
            } else if receive_new {
                if let Some(kind) = neighbor_cases::trigger(city, county, day, false) {
                    notes.push(open_case(city, county, day, kind));
                }
            }
        }
        return notes;
    }
    for i in 0..COUNT {
        // 先收回礼：答应过的事，对方迟些也会办。
        if let Some(p) = city.neighbors.list[i].promise {
            if day >= p.due {
                apply_gift(city, p.gift);
                city.neighbors.list[i].promise = None;
                notes.push(Msg::new(Kind::Good, gift_words(i, p.gift)).bulletin(Bulletin::Boat, "邻封回礼"));
            }
        }
        if let Some(ask) = city.neighbors.list[i].ask {
            if day >= ask.due {
                notes.push(refuse(city, i, true).bulletin(bulletin_for(ask.kind), "邻封逾期"));
                city.neighbors.list[i].next = day + 10;
            }
            continue;
        }
        if !receive_new || day < city.neighbors.list[i].next { continue; }
        let relation = city.neighbors.list[i].relation;
        // 关系够厚，对方先送礼；关系破了，来的就是责问。
        if relation >= 72.0 && city.neighbors.list[i].times % 2 == 1 {
            let gift = Gift::Bundles(1);
            apply_gift(city, gift);
            {
                let n = &mut city.neighbors.list[i];
                n.times += 1;
                n.next = day + 10;
                n.last = "念着旧情，先送一垛料来。";
            }
            notes.push(Msg::new(Kind::Good, gift_words(i, gift)).bulletin(Bulletin::Boat, "邻封赠礼"));
            continue;
        }
        // 关系破了，或本县朝誉扫地、邻封怕沾上，来的都是责问。
        let kind = if relation < 38.0 || city.court < 25.0 {
            AskKind::Complaint
        } else {
            ask_for(i, city.neighbors.list[i].times)
        };
        {
            let n = &mut city.neighbors.list[i];
            n.times += 1;
            n.ask = Some(Ask { kind, due: day + 3 });
        }
        let officer = city.neighbors.list[i].officer;
        let head = if kind == AskKind::Complaint {
            format!("{officer}具禀抚台：{}", complain_text(i))
        } else {
            format!("{officer}来了一封公文：{}", ask_text(kind))
        };
        notes.push(Msg::new(Kind::Warn, head).bulletin(bulletin_for(kind), "邻封来函"));
    }
    if day >= city.neighbors.exam_day {
        city.neighbors.exam_day = day + 10;
        city.neighbors.exams += 1;
        let avg = city.neighbors.avg();
        let drift = ((avg - 50.0) * 0.1).clamp(-4.0, 4.0);
        if drift.abs() >= 0.4 {
            let before = city.court;
            city.court = (city.court + drift).clamp(0.0, 100.0);
            let word = if avg >= 65.0 { "邻封称便" }
                else if avg >= 50.0 { "尚无闲话" }
                else if avg >= 35.0 { "语多推诿" }
                else { "诸县不肯作保" };
            notes.push(Msg::new(Kind::Info, format!(
                "抚台的考语下来了：邻封公文中{}（均值 {:.0}）。朝誉 {:.0} → {:.0}。",
                word, avg, before, city.court
            )).bulletin(Bulletin::Papers, "抚台考语"));
        }
    }
    notes
}
