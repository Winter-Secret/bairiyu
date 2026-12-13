//! 州县地理与灾务原案见「邻县簿 · 取材」。工期、代价和操作结果是玩法规则。

use crate::game::{City, Delta, Kind, Msg};
use crate::neighbors::{Aid, AskKind};
use crate::watch::Lane;

pub struct Choice {
    pub label: &'static str,
    pub lane: Lane,
    pub hours: u32,
    pub silver: u16,
    pub grain: u16,
    pub crew: u8,
    pub bundles: u8,
    pub effect: &'static str,
    pub returned: &'static str,
}

pub struct Case {
    pub title: &'static str,
    pub notice: &'static str,
    pub description: &'static str,
    pub evidence: &'static [&'static str],
    pub atlas: &'static str,
    pub days: u32,
    pub choices: [Choice; 2],
}

macro_rules! choice {
    ($label:literal, $lane:ident, $hours:literal, [$s:literal, $g:literal, $crew:literal, $b:literal], $effect:literal, $returned:literal) => {
        Choice { label: $label, lane: Lane::$lane, hours: $hours, silver: $s, grain: $g,
            crew: $crew, bundles: $b, effect: $effect, returned: $returned }
    };
}

const CASES: [Case; 6] = [
    Case { title: "隔水等报", notice: "接陈留来函。送水报的东路走不通，他们只有上一次量过的水位。陈留差役要知道今晚水逼近哪段，才能派人加守。",
        description: "两县派人到同一处量水，可拿到最新的对照水位。赶时限也可先把手上已知的险情告诉陈留，实测回报随后再补。",
        evidence: &["N81", "N82"], atlas: "county-east", days: 2,
        choices: [
            choice!("约陈留同测，带回对照水位", Office, 6, [55, 0, 4, 0],
                "回报后更新三日水情 · 朝誉 +2", "两县对上汛尺，把东面添守的地段列进同一份水报。"),
            choice!("先递险报，实测后补", Office, 2, [18, 0, 0, 0],
                "先通报东路风险 · 朝誉 +1", "险讯先到了陈留。对方增了一轮夜巡，仍等实测水位。"),
        ],
    },
    Case { title: "东路断了两处", notice: "陈留船户刚从东路过来，两处原渡口都被水冲坏了。等船的人还在县界，陈留要祥符这边说哪处高岸能接。",
        description: "可腾船救出界上候渡人，也可只查高处接应点，保住自己的船期。",
        evidence: &["N82", "N83", "R059"], atlas: "county-east", days: 2,
        choices: [
            choice!("腾船接应界上候渡人", Boat, 8, [130, 180, 10, 0],
                "界上 160 人转到高处 · 民心 +2 · 朝誉 +2", "渡船改在高处接应，一百六十人登岸。两县把能靠船的位置分抄在回单上。"),
            choice!("陆勘高地，先递接应图", Office, 5, [38, 0, 3, 0],
                "查出高处接应点，渡船留在祥符 · 朝誉 +1", "差役沿高地画出接应路。陈留照图另寻船只，候渡人还需再等一程。"),
        ],
    },
    Case { title: "北岸会防", notice: "河厅管两边河工，请县界两岸说清各自的险处。封丘能出一班巡守，来问祥符能否送料并派认识本岸的人。",
        description: "封丘缺料，祥符缺会找渗点的人。可合用一班船和一垛料巡北堤；也可只送县里查到的渗点，请河务官从别处调料。",
        evidence: &["N81", "N84", "R014"], atlas: "county-north", days: 2,
        choices: [
            choice!("运料并与封丘合班巡防", Boat, 7, [45, 0, 10, 1],
                "祥符北堤隐患减轻 · 朝誉 +2", "北岸收下工料。交回的界口图标出祥符这边的渗点，守堤人逐处填了险脚。"),
            choice!("留船，报河厅统筹", Office, 4, [28, 0, 2, 0],
                "交河厅协调，保留船、料和大部分人手 · 朝誉 +1", "河厅收到祥符的查勘图，可以据此另筹工料。封丘先用原班巡守，祥符北堤尚未压护。"),
        ],
    },
    Case { title: "北堤夜饭", notice: "封丘回函附上夜班名单。这班人已答应守到接班，给他们送饭的路却被水切断，夜班没人接替就要撤。",
        description: "送现粮能立即续上夜班。库里紧，可转文请府核拨，等对方另筹，封丘会记下未到的口粮。",
        evidence: &["N84", "R004", "R005"], atlas: "county-north", days: 3,
        choices: [
            choice!("把口粮送到北岸工地", Boat, 6, [30, 550, 4, 0],
                "夜班接上，北堤浸透略减 · 朝誉 +2", "粮在交班前送到，北岸换下熬夜的人。界口两侧都有人能接着巡。"),
            choice!("请府拨粮，自家留仓", Office, 4, [22, 0, 0, 0],
                "保留仓粮与渡船，北岸还须等待 · 朝誉 +1", "粮数和名簿转交府里。封丘先给眼下的工人分存粮，未承诺补足夜饭。"),
        ],
    },
    Case { title: "西路筏口", notice: "中牟来信说往祥符的西路已淹，人挤在临时接筏处。有人找得到亲友，有人过界也没处安身，中牟问你能接下来哪一批。",
        description: "城中收容会多一笔口粮和卫生负担。若棚位紧，可设界外赈点，帮愿意投亲的人续行。",
        evidence: &["N85", "R003", "R059"], atlas: "county-west", days: 2,
        choices: [
            choice!("接船入城，登记安置", Boat, 7, [85, 480, 8, 0],
                "收容 800 人 · 疫势 +3 · 民心 +2 · 朝誉 +2", "八百人在祥符这边登名，送往高地分棚。粥棚多了人，须腾手管住拥挤。"),
            choice!("在界口支锅，保留城内棚位", Office, 6, [48, 260, 5, 0],
                "界口给食和接应 · 民心 +1 · 朝誉 +1", "界口开了锅，有亲可投者沿高地续行。尚待安置的人由两边接着筹棚。"),
        ],
    },
    Case { title: "等一队长铲夫", notice: "西南的淤土把排积水的路堵了。中牟有用长铲挖沟的工班，带班人来问祥符出多少工钱口粮，挖哪段、谁跟他们一起干。",
        description: "请来整班能掘通更宽的水沟，但祥符要出津贴并留河工协办。也可先清一段，腾手守堤。",
        evidence: &["R061", "N85"], atlas: "county-west", days: 3,
        choices: [
            choice!("付工食，邀长铲夫共开水沟", Dike, 10, [145, 260, 12, 0],
                "城中积水 −1.4，西堤浸透减轻 · 朝誉 +2", "中牟的长铲工班带本县河工挖通了西南的排水口。积水回落，西堤也少受些浸泡。"),
            choice!("先开一段泄水小沟", Dike, 5, [68, 90, 6, 0],
                "城中积水 −0.5，少占河工五小时 · 朝誉 +1", "两县先打通低洼的一段。西南能放一股积水，大段还须另议工期。"),
        ],
    },
];

pub fn get(kind: AskKind) -> Option<&'static Case> {
    let index = match kind {
        AskKind::Water => 0, AskKind::Boat => 1, AskKind::Corvee => 2,
        AskKind::Grain => 3, AskKind::Refugee => 4, AskKind::Haul => 5,
        AskKind::Complaint => return None,
    };
    Some(&CASES[index])
}

pub fn choice(kind: AskKind, limited: bool) -> Option<&'static Choice> {
    get(kind).map(|case| &case.choices[usize::from(limited)])
}

pub fn filed(title: &str) -> Option<&'static Case> {
    CASES.iter().find(|case| case.title == title)
}

fn flag(kind: AskKind) -> u8 { 1 << kind as u8 }

pub fn trigger(city: &City, county: usize, day: u32, proactive: bool) -> Option<AskKind> {
    use AskKind::*;
    let n = &city.neighbors.list[county];
    if n.ask.is_some() || day + u32::from(proactive) * 2 < n.next { return None; }
    let unseen = |kind| city.neighbors.heard & flag(kind) == 0;
    let peak_close = city.neighbor_peak_close();
    let (east, north) = (city.sections[2], city.sections[1]);
    match county {
        0 if !proactive && unseen(Boat) && (city.breach > 0 || east.wet >= 70.0) => Some(Boat),
        0 if unseen(Water) && (city.report > 0 || !proactive && peak_close) => Some(Water),
        1 if !proactive && unseen(Grain) && n.cooperated && (north.wet >= 48.0 || peak_close) => Some(Grain),
        1 if !proactive && unseen(Corvee) && (peak_close || north.hazard >= 0.26) => Some(Corvee),
        2 if unseen(Haul) && city.flood >= 1.2 => Some(Haul),
        2 if !proactive && unseen(Refugee) && (city.flood >= 0.7
            || day >= 10 && peak_close && city.rain >= 0.45) => Some(Refugee),
        _ => None,
    }
}

pub fn mark_heard(city: &mut City, kind: AskKind) { city.neighbors.heard |= flag(kind); }

/// 封丘已全应过会防，北堤夜饭续函还没寄到：可提前在封丘来函处提醒。
pub fn followup_owed(city: &City, county: usize) -> bool {
    city.neighbors.list[county].cooperated
        && county == 1
        && city.neighbors.list[county].ask.is_none()
        && city.neighbors.heard & flag(AskKind::Grain) == 0
}

pub fn finish(city: &mut City, aid: Aid, option: &Choice) -> Msg {
    use AskKind::*;
    let full = !aid.half;
    match aid.kind {
        Water if full => city.fresh_report(),
        Boat if full => {
            city.sheltered += 160.0;
            city.apply(&Delta { morale: 2.0, ..Delta::ZERO });
        }
        Corvee if full => city.sections[1].hazard = (city.sections[1].hazard - 0.14).max(0.0),
        Grain if full => city.sections[1].wet = (city.sections[1].wet - 9.0).max(0.0),
        Refugee => {
            city.apply(&Delta {
                pop_n: if full { 800.0 } else { 0.0 },
                plague: if full { 3.0 } else { 0.0 },
                morale: if full { 2.0 } else { 1.0 },
                ..Delta::ZERO
            });
            if full {
                city.sheltered += 800.0;
                city.record_porridge();
            }
        }
        Haul => {
            city.flood = (city.flood - if full { 1.4 } else { 0.5 }).max(0.0);
            if full { city.sections[0].wet = (city.sections[0].wet - 6.0).max(0.0); }
        }
        _ => {}
    }
    city.sync();
    let n = &mut city.neighbors.list[aid.county];
    n.relation = (n.relation + if full { 7.0 } else { 3.0 }).min(100.0);
    n.cooperated |= full;
    n.next = city.day + if full { 4 } else { 6 };
    n.last = option.returned;
    city.court = (city.court + if full { 2.0 } else { 1.0 }).min(100.0);
    Msg::new(Kind::Good, option.returned)
}
