//! 五方议事：各出所能，知县只对实际做完的事销约。

use crate::game::{Bulletin, City, Delta, Kind, Msg, DAYS, SEC_NAMES};
use crate::magistrate::Task;
use crate::watch::Work;

pub const KEPT_TRUST: f64 = 6.0;

pub struct Side {
    pub name: &'static str,
    pub speaker: &'static str,
    pub ask: &'static str,
    pub advance: &'static str,
    days: u32,
    grant: Delta,
}

pub const SIDES: [Side; 5] = [
    Side {
        name: "士绅", speaker: "沈敬之",
        ask: "我能先开私仓。城里卖米得有个准价，乡人到了也得买得着。",
        advance: "沈家先交粮 750 石",
        days: 3, grant: Delta { grain: 750.0, ..Delta::ZERO },
    },
    Side {
        name: "农户", speaker: "王里正",
        ask: "可以匀些人给县里。大人得先让我们知道，离田近的险段究竟还能不能守。",
        advance: "邻村今日匀出夫役 18 人",
        days: 2, grant: Delta { labor: 18.0, ..Delta::ZERO },
    },
    Side {
        name: "商贾", speaker: "钱掌柜",
        ask: "我先垫船脚。请让渡船真正跑一趟，伙计还等着从货上结钱。",
        advance: "粮行先垫银 260 两",
        days: 3, grant: Delta { silver: 260.0, ..Delta::ZERO },
    },
    Side {
        name: "流民", speaker: "周三",
        ask: "我们自己能烧水、理队。大人，后来的那几家今夜还没领到一口。",
        advance: "棚户自理队伍，疫势减 3",
        days: 2, grant: Delta { plague: -3.0, ..Delta::ZERO },
    },
    Side {
        name: "河工", speaker: "老杜",
        ask: "堤上还留了一垛干料，可以先交库。请先稳住最吃水那一段，别等水漫了再来。",
        advance: "河工交出 1 垛秸料",
        days: 3, grant: Delta::ZERO,
    },
];

#[derive(Clone, Copy)]
pub struct Promise {
    pub due: u32,
    pub bank: usize,
}

#[derive(Default)]
pub struct Accords {
    pub active: [Option<Promise>; 5],
    next_offer: [u32; 5],
    last_signed: u32,
    kept_sides: u8,
    pub last_result: [Option<(u32, bool)>; 5],
    pub kept: u32,
    pub broken: u32,
}

impl Accords {
    pub fn upfront_labor(side: usize) -> f64 { SIDES[side].grant.labor }

    pub fn sides_kept(&self) -> u32 {
        self.kept_sides.count_ones()
    }

    pub fn unavailable(&self, city: &City, side: usize) -> Option<&'static str> {
        if self.active[side].is_some() { Some("前约待回报") }
        else if city.day < self.next_offer[side] { Some("对方正在料理前约") }
        else if city.fac(SIDES[side].name) < 34.0 { Some("对方暂不肯作保") }
        else if self.last_signed == city.day { Some("今日已立一约") }
        else { None }
    }

    pub fn proposed(&self, city: &City, side: usize) -> Promise {
        self.active[side].unwrap_or(Promise {
            due: (city.day + SIDES[side].days - 1).min(DAYS),
            bank: city.critical_bank(),
        })
    }

    pub fn target(side: usize, promise: Promise) -> String {
        match side {
            0 => "在市井办成一次开仓平粜".into(),
            1 => format!("到堤上亲勘{}，或调河工巡堤并收到回报", SEC_NAMES[promise.bank]),
            2 => "派渡船从邻境买回粮或秸料".into(),
            3 => "办成一次煮粥赈饥，或亲自给棚户添急粥".into(),
            _ => format!("完成{}的加筑，或亲自压护这段险脚", SEC_NAMES[promise.bank]),
        }
    }

    pub fn sign(&mut self, city: &mut City, side: usize) -> Result<Msg, &'static str> {
        if let Some(reason) = self.unavailable(city, side) { return Err(reason); }
        let spec = &SIDES[side];
        let promise = self.proposed(city, side);
        self.active[side] = Some(promise);
        self.last_signed = city.day;
        city.apply(&spec.grant);
        if side == 4 { city.bundles = city.bundles.saturating_add(1); }
        Ok(Msg::new(Kind::Good, format!(
            "{}应约。{}。定在第 {} 日夜前{}。",
            spec.speaker, spec.advance, promise.due, Self::target(side, promise)
        )))
    }

    pub fn completed(&mut self, city: &mut City, work: Work, result: Kind) -> Option<Msg> {
        for (side, item) in self.active.iter_mut().enumerate() {
            let Some(promise) = *item else { continue };
            let delivered = match work {
                Work::Order(o) => match o.def.id {
                    "granary" => side == 0,
                    "inspect" => side == 1,
                    "buygrain" | "buyfascines" => side == 2,
                    "porridge" => side == 3,
                    "dike" => side == 4 && o.target == Some(promise.bank),
                    _ => false,
                },
                Work::Personal(Task::Survey(i)) => side == 1 && i == promise.bank,
                Work::Personal(Task::ServePorridge) | Work::FieldOrder(Task::ServePorridge) => side == 3,
                Work::Personal(Task::Brace(i)) | Work::FieldOrder(Task::Brace(i)) =>
                    side == 4 && i == promise.bank && result == Kind::Good,
                _ => false,
            };
            if !delivered { continue; }
            *item = None;
            let group = &SIDES[side];
            self.next_offer[side] = city.day + 7;
            self.kept += 1;
            self.last_result[side] = Some((city.day, true));
            self.kept_sides |= 1 << side;
            city.shift_fac(group.name, KEPT_TRUST);
            city.remember(group.name, KEPT_TRUST);
            let supplies = if city.civic_pressure && side == 2
                && matches!(work, Work::Order(order) if order.def.id == "buygrain")
            {
                let before = city.market_stock;
                (city.market_stock, city.price) = City::merchant_delivery(city.market_stock, city.price);
                city.market_shortage_nights = 0;
                format!("粮行的搭船米已卸到铺面，市粮增加 {:.1} 日周转，米价现为 {:.2} 两每石。", city.market_stock - before, city.price)
            } else { String::new() };
            let msg = Msg::new(Kind::Good, format!(
                "{}验过回报，当众销约。{}的信任回升。{supplies}", group.speaker, group.name
            ));
            return Some(if supplies.is_empty() { msg } else { msg.bulletin(Bulletin::Market, "粮行搭船米到铺") });
        }
        None
    }

    pub fn close_due(&mut self, city: &mut City) -> Vec<Msg> {
        let mut notes = Vec::new();
        for (side, item) in self.active.iter_mut().enumerate() {
            let Some(promise) = *item else { continue };
            if city.day < promise.due { continue; }
            *item = None;
            let group = &SIDES[side];
            self.next_offer[side] = city.day + 8;
            self.broken += 1;
            self.last_result[side] = Some((city.day, false));
            city.shift_fac(group.name, -12.0);
            city.remember(group.name, -12.0);
            notes.push(Msg::new(Kind::Warn, format!(
                "{}等到夜里还没见回报。这一约失期，{}记下了一笔旧怨。", group.speaker, group.name
            )));
        }
        notes
    }
}
