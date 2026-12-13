//! Advice derived from the current roster, dispatch rules and known deadlines.
use super::Action;
use crate::accord::{Accords, KEPT_TRUST, SIDES};
use crate::game::{fmt_n, City, DAYS, FIELD_LEAVE_CREW, LABOR_PETITION_MIN_CREW, LABOR_PETITION_TRUST, ORDERS};
use crate::mechanism_links::time_label;
use crate::watch::{self, Watch, Work};

pub struct Step {
    pub title: &'static str,
    pub status: String,
    pub effect: String,
    pub action: Option<Action>,
    pub button: &'static str,
    pub(super) urgent_safe: bool,
}

pub struct Advice {
    pub due: u32,
    pub summary: String,
    pub steps: Vec<Step>,
}

impl Advice {
    pub fn recommended(&self) -> Option<&Step> {
        self.steps.iter().find(|step| step.urgent_safe && step.action.is_some())
    }
}

pub(super) struct Quote {
    pub(super) finish: Option<u32>,
    pub(super) signed: bool,
    pub(super) now: bool,
    pub(super) status: String,
}

fn quote(city: &City, watch: &Watch, id: &'static str, extra_crew: f64, due: u32) -> Quote {
    quote_order(city, watch, id, None, extra_crew, due)
}

pub(super) fn quote_order(city: &City, watch: &Watch, id: &'static str, bank: Option<usize>, extra_crew: f64, due: u32) -> Quote {
    let spec = watch::spec(id);
    let job = watch.active(spec.lane);
    if let Some(job) = job.filter(|job| matches!(job.work, Work::Order(ticket) if ticket.def.id == id && (bank.is_none() || bank == ticket.target))) {
        return Quote { finish: Some(job.due), signed: true, now: false,
            status: format!("已发差，预计 {} 回报。{}", time_label(job.due, true), deadline_note(job.due, due)) };
    }
    if bank.is_some_and(|i| city.sections[i].dike >= city.dike_cap() - 0.01) {
        return Quote { finish: None, signed: false, now: false, status: "此段堤顶已达上限。".into() };
    }
    // Check the regular dispatch rules. If only the daily quota is exhausted,
    // the next possible start is after midnight and the roster is rechecked then.
    let mut ready = city.clone();
    ready.ap = ready.ap.max(1);
    ready.labor += extra_crew;
    if let Err(reason) = ready.can_order(id) {
        return Quote { finish: None, signed: false, now: false, status: format!("暂不能发差，{reason}。") };
    }
    let start = job.map_or(watch.time, |job| job.due).max(if city.ap == 0 { city.day * 24 } else { watch.time });
    let finish = start + spec.hours;
    let how = if start == watch.time { "现在落签，预计" }
        else if start >= city.day * 24 { "等到次日复核差令与人手，最早" } else { "等经办人回差，最早" };
    Quote { finish: Some(finish), signed: false, now: start == watch.time,
        status: format!("{how} {} 办结。{}", time_label(finish, true), deadline_note(finish, due)) }
}

fn deadline_note(finish: u32, due: u32) -> &'static str {
    if finish <= due { "工期赶得上。" } else { "工期赶不上这次检查。" }
}

fn gain(id: &str, name: &str) -> f64 {
    ORDERS.iter().find(|order| order.id == id).and_then(|order|
        order.fac.iter().find(|(side, _)| *side == name)).map_or(0.0, |(_, delta)| *delta)
}

fn projected_farmers(city: &City, plus: f64, target: bool) -> String {
    let current = city.fac("农户");
    let after = (current + plus).min(100.0);
    let mut text = format!("农户信任 {:.1} → {after:.1}（{:+.1}）。", current, after - current);
    if target {
        text.push_str(if after >= 52.0 { "按现值可达到征夫路径的 52 点门槛。"
            } else { "单办这一项仍低于 52 点。" });
    }
    text
}

fn farmer_accord(city: &City, watch: &Watch, accords: &Accords, due: u32, target: bool) -> Step {
    let promise = accords.proposed(city, 1);
    let signed = accords.active[1].is_some();
    let grant = if signed { 0.0 } else { Accords::upfront_labor(1) };
    let limit = due.min(promise.due * 24);
    let offer = if signed { "农户约已立。".to_owned() }
        else { format!("王里正立约先给 {grant:.0} 人；巡堤需 10 人、{} 两。", city.order_silver("inspect")) };
    let patrol_gain = gain("inspect", "农户");
    let mut effect = format!("巡堤 +{patrol_gain:.0}，销约再 +{KEPT_TRUST:.0}。{}", projected_farmers(city, patrol_gain + KEPT_TRUST, target));
    if !target {
        let mut after = city.clone();
        after.shift_fac("农户", patrol_gain + KEPT_TRUST);
        after.shift_fac("河工", gain("inspect", "河工"));
        let (_, _, before, _, _) = city.projected_tilt();
        let (_, _, gap, loss, _) = after.projected_tilt();
        effect.push_str(&format!("按现局差值 {before:.1} → {gap:.1}，势倾项扣民心约 {loss:.2}。"));
    }
    if !signed {
        if let Some(reason) = accords.unavailable(city, 1) {
            return Step { title: "同王里正立约后巡堤", status: format!("{offer}眼下不能立约，{reason}。"),
                effect, action: None, button: "找王里正立约", urgent_safe: false };
        }
    }
    let work = quote(city, watch, "inspect", grant, limit);
    let timely = work.finish.is_some_and(|finish| finish <= limit);
    let action = if signed && work.now && timely { Some(Action::Order("inspect", 0)) }
        else if !signed && timely { Some(Action::Council(1)) } else { None };
    Step { title: if signed { "兑现农户约" } else { "同王里正立约后巡堤" },
        status: format!("{offer}约须在第 {} 日夜结前兑现。{}", promise.due, work.status),
        effect, action, button: if signed { "查看巡堤拟批" } else { "找王里正立约" },
        urgent_safe: timely && (work.now || work.signed) }
}

fn order_step(city: &City, watch: &Watch, due: u32, side: usize, id: &'static str, place: usize,
    target: bool) -> Step {
    let order = ORDERS.iter().find(|order| order.id == id).expect("advised order");
    let work = quote_order(city, watch, id, (id == "dike").then(|| city.critical_bank()), 0.0, due);
    let mut costs = Vec::new();
    let silver = city.order_silver(id);
    if !work.signed {
        if silver > 0.0 { costs.push(format!("{silver:.0} 两")); }
        if order.grain > 0.0 { costs.push(format!("{} 石主仓粮", fmt_n(order.grain))); }
        if order.labor > 0.0 { costs.push(format!("{:.0} 名夫役", order.labor)); }
    }
    let stock_safe = work.signed || order.grain == 0.0 || city.grain >= order.grain + city.daily_grain_need();
    let funding = if stock_safe { String::new() } else if city.grain >= order.grain {
        "办差后今夜口粮会少，先安排粮源。".into()
    } else { "现存主仓粮不足这笔支用。".into() };
    let name = SIDES[side].name;
    let effect = if target {
        let mut text = projected_farmers(city, gain(id, name), true);
        for (name, amount) in order.fac.iter().filter(|(name, _)| *name != "农户") {
            text.push_str(&format!("{name}信任 {amount:+.0}。"));
        }
        text
    } else {
        let mut after = city.clone();
        for (name, amount) in order.fac { after.shift_fac(name, *amount); }
        let trust = after.fac(name) - city.fac(name);
        let (_, _, before, _, _) = city.projected_tilt();
        let (_, _, gap, loss, _) = after.projected_tilt();
        format!("{name}信任 {trust:+.1}；按现局差值 {before:.1} → {gap:.1}，势倾项扣民心约 {loss:.2}。")
    };
    let timely = work.finish.is_some_and(|finish| finish <= due);
    let action = if work.now && timely {
        Some(if id == "dike" { Action::Bank(city.critical_bank()) } else { Action::Order(id, place) })
    } else { None };
    Step { title: order.name, status: format!("{}{}{}", if costs.is_empty() { String::new() }
            else { format!("需 {}。", costs.join("、")) }, work.status, funding),
        effect, action, button: "查看拟批", urgent_safe: stock_safe && timely }
}

pub(super) fn available_resources(city: &City, due: u32, watch: &Watch) -> String {
    format!("当前可调 {} 人，主仓 {} 石（今夜需 {} 石），库银 {} 两。距本次检查 {} 小时。",
        fmt_n(city.labor), fmt_n(city.grain), fmt_n(city.daily_grain_need()), fmt_n(city.silver), due.saturating_sub(watch.time))
}

pub fn before_petition(city: &City, watch: &Watch, accords: &Accords) -> Option<Advice> {
    let night = city.next_coalition_night();
    if city.draft_count < 2 || city.polity.ultimatum.is_some() || night >= DAYS { return None; }
    let due = night * 24;
    let signed = accords.active[1].is_some();
    let grant = if signed { 0.0 } else { Accords::upfront_labor(1) };
    let mut steps = vec![farmer_accord(city, watch, accords, due, true),
        order_step(city, watch, due, 1, "granary", 2, true)];
    let patrol = quote(city, watch, "inspect", grant, due.min(accords.proposed(city, 1).due * 24));
    let sale = quote(city, watch, "granary", 0.0, due);
    let midnight = city.day * 24;
    let sale_hours = watch::spec("granary").hours;
    let next_day_sale = city.ap == 1 && !patrol.signed && !sale.signed
        && patrol.finish.is_some_and(|finish| finish < midnight + watch::spec("inspect").hours);
    let sale_finish = sale.finish.map(|finish| if next_day_sale { finish.max(midnight + sale_hours) } else { finish });
    let reserve_nights = sale_finish.map_or(1, |finish| (finish.saturating_sub(sale_hours) / 24 + 2).saturating_sub(city.day));
    let mut summary = available_resources(city, due, watch);
    if (signed || accords.unavailable(city, 1).is_none())
        && patrol.finish.is_some_and(|finish| finish <= due.min(accords.proposed(city, 1).due * 24))
        && sale_finish.is_some_and(|finish| finish <= due)
        && (sale.signed || city.grain >= 1400.0 + city.daily_grain_need() * f64::from(reserve_nights))
    {
        let total = gain("inspect", "农户") + KEPT_TRUST + gain("granary", "农户");
        summary.push_str(&format!("农户约和一次平粜都办成时，{}{}",
            projected_farmers(city, total, true),
            if next_day_sale { "若今天先巡堤，平粜留到次日，届时重查粮和差令。" } else { "" }));
    }
    if city.labor_grievances_on(night) {
        summary.push_str("农户与河工近八日都有受损记录，补到 52 仍可能由这条路径联呈。");
    }
    if !steps[0].urgent_safe {
        steps.push(order_step(city, watch, due, 1, "inspect", 0, true));
    }
    Some(Advice { due, summary, steps })
}

pub fn tilt(city: &City, watch: &Watch, accords: &Accords) -> Option<Advice> {
    let (_, low, _, loss, _) = city.projected_tilt();
    let conflict = city.power_pair();
    if loss == 0.0 && conflict.is_none() { return None; }
    let side = conflict.map_or(low, |(_, weak, _)| weak);
    let due = conflict.map_or(city.day * 24, |_| {
        let day = crate::events::first_power_day(city).max(city.day + u32::from(watch.hour() >= 12));
        (day * 24 - 12).min(city.day * 24)
    });
    let mut steps = if side == 1 { vec![farmer_accord(city, watch, accords, due, false)] } else { Vec::new() };
    let orders: &[(&str, usize)] = match side {
        0 => &[("tribute", 1)],
        1 => &[("granary", 2), ("inspect", 0)],
        2 => &[("buygrain", 2)],
        3 => &[("porridge", 2), ("medicine", 2)],
        _ => &[("inspect", 0), ("dike", 0)],
    };
    steps.extend(orders.iter().map(|&(id, place)| order_step(city, watch, due, side, id, place, false)));
    let mut summary = available_resources(city, due, watch);
    summary.push_str(&format!("优先处理{}的处境。信任与势倾扣减按现在的盘面试算。", SIDES[side].name));
    Some(Advice { due, summary, steps })
}

pub fn petition(city: &City, watch: &Watch) -> Option<Advice> {
    let terms = city.labor_petition()?;
    let due = terms.due * 24;
    let signed = city.polity.labor_reply.is_some();
    let last = watch.jobs.iter().filter_map(|job| match job.work {
        Work::Order(ticket) if ticket.def.id == "conscript" && job.due <= due => Some((job.due - 1) / 24 + 1),
        _ => None,
    }).fold(city.last_conscript, u32::max);
    let stop_day = last + 3;
    let stoppable = stop_day <= terms.due;
    let mut summary = available_resources(city, due, watch);
    if stoppable {
        summary.push_str(&format!("按已完成和已发的差务，停征最早第 {} 日达三日。到期仍须留足 {:.0} 名可调夫役。",
            stop_day.max(city.day), LABOR_PETITION_MIN_CREW));
    } else {
        summary.push_str(&format!("已发或办完的征夫会使停征到第 {stop_day} 日才满三日，赶不上点役册的期限。"));
    }
    let returns: f64 = watch.jobs.iter().filter(|job| job.due <= due && job.returns_crew_at(job.due))
        .map(|job| job.work.crew()).sum();
    if returns > 0.0 {
        summary.push_str(&format!("已排差务在期限内预计有 {returns:.0} 人回班。"));
    }
    if city.day < terms.due { summary.push_str("次晨重新点役，照新人数再核。"); }
    let favor = city.favor_of("农户");
    let mut steps = Vec::new();
    if !signed {
        let release = (city.labor - FIELD_LEAVE_CREW).max(0.0);
        steps.push(Step { title: "放一班回田", status: format!("现在回批后眼下余 {release:.0} 人。{}",
                if city.labor < FIELD_LEAVE_CREW { "当前不足十二人，须先补人手。"}
                else if release < LABOR_PETITION_MIN_CREW { "较到期线偏少，须等回班或另调人。" } else { "眼下人数留得住。" }),
            effect: format!("到期前少调 {FIELD_LEAVE_CREW:.0} 人，农户信任 +{:.0}。",
                LABOR_PETITION_TRUST.min(100.0 - city.fac("农户"))),
            action: (city.labor >= FIELD_LEAVE_CREW).then_some(Action::Council(1)), button: "查看点役册",
            urgent_safe: stoppable && release >= LABOR_PETITION_MIN_CREW });
        steps.push(Step { title: "保留原堤班", status: format!("回批后现有 {:.0} 人可调。{}", city.labor,
                if city.labor < LABOR_PETITION_MIN_CREW { "眼下到期人数仍不足。" } else { "保留当前抢险余力。" }),
            effect: format!("农户信任 −{LABOR_PETITION_TRUST:.0}，仍须停征满三日。"),
            action: Some(Action::Council(1)), button: "查看点役册",
            urgent_safe: stoppable && city.labor >= LABOR_PETITION_MIN_CREW });
    }
    if city.labor < LABOR_PETITION_MIN_CREW + if signed { 0.0 } else { FIELD_LEAVE_CREW } {
        steps.push(Step { title: "请王里正通融补人", status: if favor > 0 {
                format!("尚有人情 {favor} 份，当场增调 35 人；当前可调约到 {:.0} 人。", city.labor + 35.0)
            } else { "农户的人情已用完，须等回班或调整其余差务。".into() },
            effect: "农户信任 −3。用的是已有的人情，停征记录照旧。".into(),
            action: (favor > 0).then_some(Action::Council(1)), button: "去点役册调人", urgent_safe: stoppable });
    }
    Some(Advice { due, summary, steps })
}
