//! 案头预警只用当前可见局势、已领差务与公开汛期，不读取未来抽签。
use crate::accord::{Accords, SIDES};
use crate::game::{City, CLINIC_CAPACITY, CLINIC_EXTRA_CARE, CLINIC_OVERLOAD_COUNT, CLINIC_WATCH_COUNT, DAYS, MARKET_EMPTY_STOCK, ORDERS, SEC_NAMES};
use crate::magistrate::{Desk, Task};
use crate::story::{self, Status, Story};
use crate::watch::{self, Lane, Watch, Work};

#[derive(Clone, Copy)]
pub enum Action {
    Order(&'static str, usize),
    Bank(usize),
    Field(Task),
    Case(usize, usize),
    Council(usize),
    Neighbor,
    Accounts,
    Gate,
    Mouth,
    River,
}

pub struct Alert {
    pub key: String,
    pub topic: &'static str,
    pub title: String,
    pub detail: String,
    pub action: Action,
    pub due: u32,
    pub urgent: bool,
}

pub fn order_name(id: &str) -> &'static str {
    ORDERS.iter().find(|o| o.id == id).map_or("差务", |o| o.name)
}

fn clock(time: u32) -> String {
    if time > 0 && time % 24 == 0 { return format!("第 {} 日子正", time / 24); }
    format!("第 {} 日 {:02}:00", time / 24 + 1, time % 24)
}

fn signed_order(work: Work, ids: &[&str]) -> bool {
    matches!(work, Work::Order(ticket) if ids.contains(&ticket.def.id))
}

fn timely_river_action(city: &City, watch: &Watch, bank: usize, due: u32) -> (Action, String) {
    let ready_by = |id: &str| {
        let spec = watch::spec(id);
        let free = watch.active(spec.lane).map_or(watch.time, |job| job.due.max(watch.time));
        city.can_order(id).is_ok() && free + spec.hours <= due
    };
    if let Some(job) = watch.jobs.iter().filter(|job| job.due <= due)
        .filter(|job| signed_order(job.work, &["dike"]) && job.target() == Some(bank) || signed_order(job.work, &["canal", "dredge"]))
        .min_by_key(|job| job.due) {
        return (Action::River, format!("「{}」已发令，预计 {} 回报。回报后重看余量。", job.name(), clock(job.due)));
    }
    for (id, action) in [("dike", Action::Bank(bank)), ("canal", Action::Order("canal", 0)), ("dredge", Action::Order("dredge", 0))] {
        if ready_by(id) && (id != "dike" || city.sections[bank].dike < city.dike_cap() - 0.01) {
            return (action, format!("{}能赶在预估水头前回报。{}", order_name(id), order_timing(city, watch, id, Some(bank).filter(|_| id == "dike"), due)));
        }
    }
    if ready_by("relocate") {
        return (Action::Order("relocate", 0), "现有班房赶不上护堤，迁民能先完成。此举可减伤亡。".into());
    }
    (Action::River, "按现有班房和工期，护堤、分洪、撤人都赶不上这一轮。查余量，备好后续抢险。".into())
}

fn order_timing(city: &City, watch: &Watch, id: &str, bank: Option<usize>, due: u32) -> String {
    let spec = watch::spec(id);
    let active = watch.active(spec.lane);
    let name = order_name(id);
    if let Some(job) = active.filter(|job| signed_order(job.work, &[id]) && (bank.is_none() || bank == job.target())) {
        let note = if job.due > due { "，赶不上这一轮" } else { "" };
        return format!("{name}已发令，{}回报{note}。", clock(job.due));
    }
    if let Err(reason) = city.can_order(id) {
        if city.ap > 0 { return format!("目前{name}受限（{reason}）。"); }
    }
    let next_muster = if city.ap == 0 { city.day * 24 + 1 } else { watch.time };
    let start = active.map_or(next_muster, |job| job.due.max(next_muster));
    let finish = start + spec.hours;
    let time = if start > watch.time { format!("等班，最早约{}办完", clock(finish)) } else { format!(" {} 小时", spec.hours) };
    let note = if finish > due { "，赶不上这一轮" } else { "" };
    format!("{name}需{time}{note}。")
}

fn project_river(city: &City, watch: &Watch, alerts: &mut Vec<Alert>) {
    let known_crest = city.crest_outlook(watch.hour()).filter(|crest| crest.days <= 3 && crest.peak_in <= 4);
    if city.breach > 0 && city.mouth < 3 {
        let (bundles, silver, crew, hours) = city.mouth_quote();
        let detail = if city.bundles < bundles {
            format!("现有 {} 垛，本步需 {bundles} 垛。口门任其进水，其他堤段仍有再溃风险。{}",
                city.bundles, order_timing(city, watch, "buyfascines", None, watch.time + 12))
        } else if city.mouth_rough() {
            "水太急，强行合龙会丢料。先压水。再决一次就会提前结报。".into()
        } else if hours > 0 {
            format!("本步需 {hours} 小时、{silver:.0} 两及 {crew:.0} 名夫役。再决一次就会提前结报。")
        } else {
            "先验漏再压实。再决一次就会提前结报。".into()
        };
        alerts.push(Alert { key: "mouth".into(), topic: "口门", title: "口门尚未合龙".into(), detail, action: Action::Mouth, due: watch.time, urgent: true });
    }
    let routine_inspection_covered = city.last_inspect == city.day
        || watch.active(Lane::Dike).is_some_and(|job| signed_order(job.work, &["inspect"]));
    for (i, name) in SEC_NAMES.iter().enumerate() {
        if city.breach > 0 && city.breach_sec == i && city.mouth < 3 { continue; }
        let margin = city.bank_clearance(i);
        let breach_risk = city.bank_breach_risk_today(i);
        let mut climb = 0.0;
        let crossing = (1..=30).find(|offset| {
            climb += city.hourly_rise();
            if city.report > 0 && watch.hour() + offset < 24 {
                climb += city.crests.iter().filter(|(hour, _)| *hour == watch.hour() + offset).map(|(_, rise)| rise).sum::<f64>();
            }
            margin <= climb
        });
        let action;
        let (title, detail, due, urgent) = if margin <= 0.0 {
            action = Action::River;
            (format!("{name}已漫顶"), "继续冲刷可能溃口。当前以抢险和减伤为先，先核对堤况与人手。".into(), watch.time, true)
        } else if let Some(hours) = crossing {
            let due = watch.time + hours;
            let (choice, timing) = timely_river_action(city, watch, i, due);
            action = choice;
            (format!("{name}约 {hours} 小时内可能漫顶"),
                format!("按眼下涨幅和已报水头估算。{timing}"), due, hours <= 10)
        } else if let Some(crest) = &known_crest {
            if margin <= crest.rise + 0.35 {
                let stage_day = city.day + crest.days;
                let first_reported = if crest.days == 0 && city.report > 0 {
                    city.crests.iter().filter(|(hour, _)| *hour > watch.hour()).map(|(hour, _)| *hour).min()
                } else { None };
                let due = first_reported.map_or((stage_day - 1) * 24, |hour| (stage_day - 1) * 24 + hour).max(watch.time);
                let (choice, timing) = if crest.days == 0 && first_reported.is_none() {
                    (Action::Order("report", 1), "塘报还没确认到时。可先查水头，留出抢险班房。".into())
                } else { timely_river_action(city, watch, i, due) };
                action = choice;
                let when = if crest.days == 0 { "今日".into() } else { format!("约 {} 日后", crest.days) };
                (format!("{name}可能扛不住{}", crest.name),
                    format!("{when}起开始涨水，估计峰顶只余 {:.1} 尺。{timing}", (margin - crest.rise) * 10.0), due,
                    crest.days == 0 || crest.days <= 1 && margin <= crest.rise)
            } else if margin <= 0.65 || city.sections[i].wet >= 58.0 || breach_risk >= 0.0015 {
                action = Action::Order("inspect", 0);
                (format!("{name}需要巡查"), format!("迎水距堤顶 {:.1} 尺，浸透 {:.0}/100。堤脚可能先于漫顶出险。",
                    margin * 10.0, city.sections[i].wet), watch.time + 36, margin <= 0.30)
            } else { continue; }
        } else if margin <= 0.65 || city.sections[i].wet >= 58.0 || breach_risk >= 0.0015 {
            action = Action::Order("inspect", 0);
            (format!("{name}需要巡查"), format!("迎水距堤顶 {:.1} 尺，浸透 {:.0}/100。先巡查渗水和裂缝，水位没过堤顶也可能出险。",
                margin * 10.0, city.sections[i].wet), watch.time + 36, margin <= 0.30)
        } else { continue; };
        if routine_inspection_covered && !urgent && matches!(action, Action::Order("inspect", _)) { continue; }
        alerts.push(Alert { key: format!("bank-{i}"), topic: "堤防", title, detail, action, due, urgent });
    }
}

struct SupplyNight {
    taxable_flood: bool,
    stock: f64,
    price: f64,
    starving: bool,
    shortage: bool,
    crowd: bool,
    waiting: u32,
    intake: u32,
    plague: f64,
    delayed: bool,
}

fn project_nights(city: &City, watch: &Watch, desk: &Desk, accords: &Accords) -> Vec<SupplyNight> {
    let mut grain = city.grain;
    let mut price = city.price;
    let mut stock = city.market_stock;
    let mut shortage_nights = city.market_shortage_nights;
    let mut crowd_reported = city.market_crowd_reported();
    let mut merchant_due = accords.active[2].map(|promise| promise.due);
    let mut porridge_ends = city.porridge_relief_ends();
    let mut orderly_until = city.shelter_queues_until();
    let mut waiting = city.clinic_waiting;
    let mut overload = city.clinic_overload_nights;
    let mut plague = city.plague;
    let mut flood = city.flood;
    let mut out = Vec::new();
    for offset in 0..6.min(DAYS - city.day + 1) {
        let day = city.day + offset;
        let end = day * 24;
        for job in watch.jobs.iter().filter(|job| (end - 24..=end).contains(&job.due) && (offset == 0 || job.due > end - 24)) {
            let completion_day = (job.due.saturating_sub(1) / 24) + 1;
            match job.work {
                Work::Order(ticket) => match ticket.def.id {
                    "buygrain" => {
                        grain += 2200.0;
                        price = (price * if city.midseason_relief { 1.02 } else { 1.06 }).min(1.4);
                        if city.civic_pressure && merchant_due.take().is_some_and(|due| due >= completion_day) {
                            (stock, price) = City::merchant_delivery(stock, price);
                            shortage_nights = 0;
                        }
                    }
                    "buyfascines" => { merchant_due = None; }
                    "relief" => grain += crate::game::relief_amount(city.court).0,
                    "porridge" => { porridge_ends = completion_day + 3; plague += if city.fac("流民") < 30.0 { 6.0 } else { 3.0 }; }
                    "medicine" => { waiting = waiting.saturating_sub(CLINIC_EXTRA_CARE); plague = (plague - 20.0).max(0.0); }
                    "bury" => plague = (plague - 12.0).max(0.0),
                    "granary" => {
                        stock = (stock + 5.0).min(10.0);
                        shortage_nights = 0;
                        crowd_reported = false;
                        price = (price * if city.fac("商贾") < 32.0 || city.fac("士绅") < 32.0 { 0.96 } else { 0.90 }).max(0.22);
                    }
                    _ => {}
                },
                Work::FieldOrder(Task::OpenReserve) => grain += desk.reserve,
                Work::FieldOrder(Task::SplitQueue) => { orderly_until = completion_day + 3; plague = (plague - 3.0).max(0.0); }
                Work::FieldOrder(Task::ServePorridge) => porridge_ends = completion_day + 3,
                Work::CountyCase(id, index) => {
                    if let Some(case) = story::find(id) {
                        match case.options[index].effect {
                            story::Effect::Grain(amount) => grain += amount,
                            story::Effect::Care(change) => plague = (plague - change).max(0.0),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        let need = city.daily_grain_need();
        let starving = grain < need;
        grain = (grain - need).max(0.0);
        if city.midseason_relief {
            stock = (stock + city.market_turnover(day, flood > 0.0)).clamp(0.0, 10.0);
            price = city.market_night_price(price, stock, day, flood > 0.0);
            shortage_nights = if stock <= MARKET_EMPTY_STOCK { shortage_nights + 1 } else { 0 };
            if stock >= 4.5 { crowd_reported = false; }
        }
        plague = (plague + city.plague_night_change(day, flood > 0.0, starving, day < orderly_until)).clamp(0.0, 100.0);
        let staple_stress = city.civic_pressure && day >= porridge_ends && City::market_hardship(price, stock) >= 0.65;
        let intake = if city.midseason_relief {
            city.clinic_night_intake(day, plague, flood > 0.0, starving, day < orderly_until, staple_stress)
        } else { 0 };
        waiting = (waiting + intake).saturating_sub(CLINIC_CAPACITY);
        overload = if waiting >= CLINIC_OVERLOAD_COUNT { overload + 1 } else { 0 };
        let delayed = city.clinic_pressure_enabled && overload >= 2;
        if delayed { plague = (plague + City::clinic_pressure(waiting, overload)).min(100.0); }
        out.push(SupplyNight {
            taxable_flood: flood > 1.0,
            stock, price, starving, shortage: shortage_nights > 0,
            crowd: !crowd_reported && City::market_crowd_conditions(shortage_nights, price, day < porridge_ends),
            waiting, intake, plague, delayed,
        });
        flood = (flood - 1.0).max(0.0);
    }
    out
}

fn essentials(city: &City, watch: &Watch, desk: &Desk, accords: &Accords, alerts: &mut Vec<Alert>) {
    let nights = project_nights(city, watch, desk, accords);
    let due = |index: usize| (city.day + index as u32) * 24;
    let next_hours = |index| due(index).saturating_sub(watch.time);
    let Some(tonight) = nights.first() else { return; };
    if let Some(index) = nights.iter().position(|n| n.starving) {
        let need = city.daily_grain_need();
        let eta = due(index);
        let can_release = desk.reserve > 0.0 && watch.time + Task::OpenReserve.hours() <= eta
            && !watch.busy(Lane::Office);
        let action = if can_release { Action::Field(Task::OpenReserve) } else { Action::Order("buygrain", 2) };
        let reserve = if desk.reserve > 0.0 { format!("高仓另有 {:.0} 石，可以查启封。", desk.reserve) }
            else { "邻境购粮要等船，银紧时可查请赈资格。".into() };
        alerts.push(Alert { key: "grain".into(), topic: "官仓", title: format!("估计第 {} 日夜缺口粮", city.day + index as u32),
            detail: format!("今夜约需 {:.0} 石，主仓还有 {:.0} 石。仓空会扣民心并有饿殍。{}{reserve}",
                need, city.grain, order_timing(city, watch, "buygrain", None, eta)),
            action, due: eta, urgent: next_hours(index) <= 48 });
    } else if city.grain < city.daily_grain_need() * 12.0 && !watch.jobs.iter().any(|job| signed_order(job.work, &["buygrain", "relief"])) {
        let nights_left = (city.grain / city.daily_grain_need().max(1.0)).floor();
        alerts.push(Alert { key: "grain".into(), topic: "官仓", title: format!("主仓约还能支 {:.0} 夜", nights_left),
            detail: "眼下的粮只够这些夜。平粜、赈粥或口门冲仓还会耗粮。算清渡船工期，给购粮留一个班次。".into(),
            action: Action::Order("buygrain", 2), due: (city.day + nights_left as u32) * 24, urgent: false });
    }
    if let Some(index) = nights.iter().position(|n| n.shortage || n.stock <= 5.0 && n.stock < city.market_stock
            || city.civic_pressure && City::market_hardship(n.price, n.stock) >= 0.30) {
        if city.midseason_relief {
            let empty = nights.iter().position(|n| n.shortage);
            let crowd = nights.iter().position(|n| n.crowd);
            let severity = crowd.or(empty).unwrap_or(index);
            let title = if let Some(i) = crowd { format!("第 {} 日夜有聚众之虞", city.day + i as u32) }
                else if city.market_shortage_nights > 0 { "市粮已经有铺断供".into() }
                else if let Some(i) = empty { format!("粮铺约第 {} 日夜断供", city.day + i as u32) }
                else if city.civic_pressure && City::market_hardship(nights[severity].price, nights[severity].stock) >= 0.30 {
                    "米价与缺货正在挤压街市".into()
                } else { "到粮跟不上，粮铺周转转紧".into() };
            let safe_to_sell = city.grain - 1400.0 >= city.daily_grain_need() * 3.0;
            let promise_no_sell = city.polity.ultimatum.is_some_and(|u| u.kind == 0);
            let arrives = watch.time + crate::watch::spec("buygrain").hours;
            let active = accords.active[2].is_some_and(|promise| arrives <= promise.due * 24);
            let can_fund = if active { city.silver >= city.buy_cost() }
                else { accords.unavailable(city, 2).is_none() && city.silver + 260.0 >= city.buy_cost() };
            let convoy = city.civic_pressure && (!safe_to_sell || promise_no_sell) && can_fund
                && arrives <= due(severity) && !watch.busy(Lane::Boat);
            let id = if safe_to_sell && !promise_no_sell { "granary" }
                else if convoy { "buygrain" }
                else if city.grain - 800.0 >= city.daily_grain_need() * 3.0 { "porridge" } else { "buygrain" };
            let note = if convoy && active { "可按已有商约派船。官米进主仓，搭船米进粮铺。" }
                else if convoy { "可以先和商贾谈购粮约，官米进主仓，搭船米进粮铺。" }
                else if promise_no_sell { "联呈正在禁平粜，再卖可能招致罢市。" }
                else if !safe_to_sell { "先保官仓口粮，免得平粜后两头缺粮。" } else { "有余粮可平粜，买不起粮的人可先赈粥。" };
            let cost = if city.civic_pressure {
                format!("若届时仍如此，商税约少 {:.0}%，买不起米的住户也会受影响。", City::market_hardship(nights[severity].price, nights[severity].stock) * 24.0)
            } else { String::new() };
            alerts.push(Alert { key: "market".into(), topic: "市粮", title,
                detail: format!("照眼下货路，粮铺存粮约 {:.1} 日，届时米价估 {:.2} 两／石。{cost}{}{note}",
                    city.market_stock, nights[severity].price, order_timing(city, watch, id, None, due(severity))),
                action: if convoy { Action::Council(2) } else { Action::Order(id, 2) }, due: due(severity), urgent: next_hours(severity) <= 48 && (crowd.is_some() || empty.is_some()) });
        }
    }
    let disease = nights.iter().position(|n| n.plague > 48.0);
    let delay = nights.iter().position(|n| n.delayed);
    let overload = nights.iter().position(|n| n.waiting >= CLINIC_OVERLOAD_COUNT);
    let in_transit = |id| watch.jobs.iter().any(|job| signed_order(job.work, &[id]));
    let joint_risk = city.grain < city.daily_grain_need() * 12.0 && (delay.is_some() || disease.is_some())
        && !in_transit("buygrain") && !in_transit("medicine");
    if joint_risk {
        let buy = city.buy_cost_at(tonight.price);
        let medicine = city.order_silver("medicine");
        let tomorrow = city.silver + city.nightly_tax(city.day, tonight.taxable_flood, tonight.plague, tonight.price, tonight.stock);
        if tomorrow < buy + medicine {
            let cause = if city.day < city.polity.market_closed || tonight.taxable_flood || tonight.plague > 50.0 || city.civic_pressure && City::market_hardship(tonight.price, tonight.stock) >= 0.30 {
                "闭市、缺货、积水或疫势正在压低商税。"
            } else { "" };
            let action = if city.can_order("relief").is_ok() {
                Action::Order("relief", 1)
            } else if desk.reserve > 0.0 { Action::Field(Task::OpenReserve) } else { Action::Accounts };
            alerts.push(Alert { key: "relief-budget".into(), topic: "钱粮", title: "购粮和施药可能凑不齐银".into(),
                detail: format!("照今夜税入，明晨约有 {:.0} 两。按估计米价，购粮与施药共需约 {:.0} 两，差 {:.0} 两。{cause} 可查高仓、请赈资格，并按两项险期先救最急的一头。",
                    tomorrow, buy + medicine, buy + medicine - tomorrow),
                action, due: city.day * 24, urgent: nights[0].starving || nights[0].delayed || nights[0].plague > 48.0 });
        }
    }
    let crew = nights.iter().take((DAYS - city.day) as usize).position(|n| city.clinic_crew_loss(n.waiting) > 0.0);
    let queue = nights.iter().position(|n| n.waiting >= CLINIC_WATCH_COUNT);
    let severe = [disease, delay, crew, overload].into_iter().flatten().min();
    if let Some(index) = severe.or(queue)
        .or_else(|| (!city.civic_pressure && (tonight.intake > CLINIC_CAPACITY || city.clinic_waiting >= CLINIC_WATCH_COUNT)).then_some(0))
    {
        let when = city.day + index as u32;
        let (title, effect) = if disease == Some(index) {
            (format!("第 {when} 日夜可能有病亡"), format!("若不干预，疫势估到 {:.1}，超过 48 会有病亡。", nights[index].plague))
        } else if delay == Some(index) {
            (format!("第 {when} 日夜候诊延误会推高疫势"), "连续两夜待诊达 26 人后，夜里会额外添疫势、减民心，病亡线仍是 48。".into())
        } else if crew == Some(index) {
            (format!("病坊积压可能影响第 {} 日点役", when + 1),
                format!("若不干预，约 {} 人候诊，次晨可调夫役少 {:.0} 人。", nights[index].waiting, city.clinic_crew_loss(nights[index].waiting)))
        } else if overload == Some(index) {
            (format!("病坊约第 {when} 日夜积压"), if city.clinic_pressure_enabled { "满 26 人连续两夜就会额外添疫势、减民心。".into() } else { "每多一夜候诊积压，就有更多人等不到接诊。".into() })
        } else {
            ("病坊需要提前疏开".into(), format!("按眼下压力，今晚估新到 {} 人，夜里只能看 {} 人，结账时约 {} 人候诊。",
                tonight.intake, CLINIC_CAPACITY, tonight.waiting))
        };
        let rain_pressure = city.clinic_weather_load(city.day) > 0;
        let prefer_queue = disease.is_none() && city.clinic_waiting < 18
            && (city.shelter_is_crowded() || city.flood > 0.0 || rain_pressure)
            && city.shelter_queues_until() <= city.day;
        let action = if prefer_queue { Action::Field(Task::SplitQueue) } else { Action::Order("medicine", 2) };
        let action_text = if prefer_queue {
            let visit = desk.unavailable(Task::SplitQueue, city) == Some("先走访粥棚");
            format!("{}分棚两小时，缓三夜的新增。", if visit { "先走访一小时，再调差房" } else { "现在可看" })
        } else {
            let timing = order_timing(city, watch, "medicine", None, due(index));
            if city.shelter_is_crowded() || city.flood > 0.0 || rain_pressure {
                format!("{timing}施药先清积压，分棚可少添新病家。")
            } else { timing }
        };
        let reason = city.clinic_conditions(city.flood > 0.0, tonight.starving).join("、");
        let cause = if reason.is_empty() { String::new() } else { format!("眼下有{reason}。") };
        alerts.push(Alert { key: "clinic".into(), topic: "病坊", title,
            detail: format!("现有 {} 人候诊。{cause}{effect}{action_text}", city.clinic_waiting),
            action, due: due(index), urgent: disease.is_some() && next_hours(index) <= 48
                || (delay.is_some() || crew.is_some()) && next_hours(index) <= 36 || city.clinic_waiting >= CLINIC_OVERLOAD_COUNT });
    }
}

fn case_consequence(case: &story::Case) -> &'static str {
    match case.id {
        1 => "误期会加深东堤隐患。",
        3 => "误期由城门官先行封门，流民信任会跌。",
        5 => "误期会加深西、北堤隐患。",
        7 | 11 => "误期米价会直接抬高 0.08 两。",
        12 | 13 | 17 => "误期会减民心、添疫势。",
        19 | 21 => "误期会降低河工信任。",
        24 => "误期会立即少 12 名夫役，之后每天点卯仍会少人。",
        33 => "误期会降低农户信任。",
        _ => case.missed,
    }
}

fn governance(city: &City, watch: &Watch, accords: &Accords, story: &Story, gate_ready: bool, alerts: &mut Vec<Alert>) {
    let now = watch.time;
    let night = city.day * 24;
    let lowest = city.angry();
    let push = |alerts: &mut Vec<Alert>, key: &str, topic, title: String, detail, action, due, urgent| {
        alerts.push(Alert { key: key.into(), topic, title, detail, action, due, urgent });
    };
    for case in story::CASES {
        let Status::Open { due } = story.state(case) else { continue; };
        let earliest = case.options.iter()
            .filter(|o| city.silver >= f64::from(story.silver(case, o)) && city.grain >= f64::from(o.grain)
                && city.labor + watch.active(o.lane).map_or(0.0, |job| job.work.crew()) >= f64::from(o.crew))
            .map(|o| watch.active(o.lane).map_or(now, |job| job.due) + story.duration(case, o)).min();
        let hrs = due.saturating_sub(now);
        let slack = due.saturating_sub(earliest.unwrap_or(due));
        let timing = match earliest {
            None => format!("还剩 {hrs} 小时，现有钱粮和可用夫役不够。打开来报，核对各项所缺。"),
            Some(finish) if finish > due => "按眼下班房，最短一项也难在限内做完。".into(),
            _ => format!("距结案还剩 {hrs} 小时。扣掉办差和等班，最快的一项还可等 {slack} 小时。"),
        };
        push(alerts, &format!("case-{}", case.id), "县案", format!("「{}」待办", case.title),
            format!("{timing}{}", case_consequence(case)), Action::Case(case.id, usize::from(case.place)),
            due, earliest.is_some() && slack <= 10 || earliest.is_none() && hrs <= 24);
    }
    for (side, promise) in accords.active.iter().enumerate() {
        let Some(promise) = promise else { continue; };
        let id = ["granary", "inspect", "buyfascines", "porridge", "dike"][side];
        let ids: &[&str] = if side == 2 { &["buygrain", "buyfascines"] } else { &[id] };
        let due = promise.due * 24;
        let covered = watch.jobs.iter().any(|job| job.due <= due && match job.work {
            Work::Personal(Task::Survey(bank)) => side == 1 && bank == promise.bank,
            Work::FieldOrder(Task::ServePorridge) => side == 3,
            Work::Order(_) => signed_order(job.work, ids) && (side != 4 || job.target() == Some(promise.bank)),
            _ => false,
        });
        if covered { continue; }
        let (id, task) = match side {
            4 => (id, Action::Bank(promise.bank)),
            2 if city.can_order("buygrain").is_ok() => ("buygrain", Action::Order("buygrain", 2)),
            _ => (id, Action::Order(id, [2, 0, 0, 2, 0][side])),
        };
        push(alerts, &format!("accord-{side}"), "承诺", format!("与{}的约第 {} 日夜到期", SIDES[side].name, promise.due),
            format!("须{}。逾期信任 −12，并记一笔旧怨。{}",
                Accords::target(side, *promise), order_timing(city, watch, id, (side == 4).then_some(promise.bank), due)),
            task, due, due.saturating_sub(now) <= 30);
    }
    if let Some(u) = city.polity.ultimatum {
        let due = u.due * 24;
        let consequence = ["罢市会让商税只剩常额的四成半，并推高粮价。", "抗役后约三日堤工出力打折。",
            "粮行遭抢会损失一成仓粮与最多 180 两，还会拖累民心。"][u.kind as usize];
        push(alerts, "ultimatum", "联呈", "两方联呈有期限".into(),
            format!("{}{} 可先去听两方，用眼下钱粮和差务核对条件。", city.ultimatum_text().unwrap_or_default(), consequence),
            Action::Council(u.a), due, due.saturating_sub(now) <= 30);
    } else if let Some((a, b, kind, day)) = (city.day..=(city.day + 2).min(DAYS)).find_map(|day|
        city.coalition_candidate(day).map(|(a, b, kind)| (a, b, kind, day))) {
        let remedy = ["先问粮行的卖价与供粮条件，避免连续平粜或劝分。",
            "避免再征夫，先查能否调别处的夫役。",
            "查棚户口粮和米价，能开粥就先留下份额。"][kind as usize];
        push(alerts, "coalition", "五方", format!("{}与{}可能联呈", city.factions[a].name, city.factions[b].name),
            format!("照眼下信任和积怨，约第 {day} 日夜具备联呈条件。{remedy}"), Action::Council(a), day * 24, false);
    }
    for (index, county) in city.neighbors.list.iter().enumerate() {
        let Some(ask) = county.ask else { continue; };
        let due = ask.due.saturating_sub(1) * 24;
        let consequence = if city.neighbors.historical { "过期扣往来 5 点、朝誉 1 点。若无力支援，可明确回函。" }
            else { "过期会伤往来，并影响之后的求援与考语。" };
        push(alerts, &format!("neighbor-{index}"), "邻县", format!("{}来函第 {} 日夜前答复", county.name, ask.due.saturating_sub(1)),
            consequence.into(), Action::Neighbor, due, due.saturating_sub(now) <= 24);
    }
    if (city.day == 11 && watch.hour() >= 16 || city.day == 12 && watch.hour() < crate::gate::OPEN) && !gate_ready {
        let due = 11 * 24 + crate::gate::OPEN;
        let start = watch.active(Lane::Dike).map_or(now, |job| job.due);
        let detail = if watch.jobs.iter().any(|job| matches!(job.work, Work::GatePrep)) {
            "转砖已在办理。等河工回报，晚间先运砖封门，再安排渡船救人。".into()
        } else if start + crate::gate::PREP_HOURS > due {
            "眼下河工来不及转砖，傍晚的砖船将多用一小时。开局先排封门与救人的船次。".into()
        } else {
            format!("{}前完成转砖，晚间第一趟可少用一小时。错过封门会使城门进水，晚接人也会有人遇险。", clock(due))
        };
        push(alerts, "gate", "南门", "南门天黑前要备砖".into(), detail, Action::Gate, due, due.saturating_sub(now) <= 6);
    }
    if city.court < 45.0 {
        push(alerts, "court", "朝誉", format!("朝誉 {:.0}，请赈受限", city.court),
            format!("要到 45 才能奏请赈粮。低于 15 会罢官。{}", order_timing(city, watch, "tribute", None, night)),
            Action::Order("tribute", 1), night, city.court < 24.0);
    }
    if city.cover_up || city.bribe {
        push(alerts, "audit", "御史", "奏报可能被追查".into(), if city.cover_up {
            "粉饰安澜尚未销案。此时决口会额外扣朝誉 22。先巡险段，避免再报平安。".into()
        } else { "送过的程仪可能被查出。先留意后续案卷与朝誉，钱粮不要全押在请赈上。".into() },
            Action::Order("inspect", 0), night, city.cover_up && city.court < 38.0);
    }
    if city.morale < 47.0 || lowest.value < 24.0 {
        let danger = city.morale < 41.0 && lowest.value < 18.0;
        let side = city.factions.iter().position(|f| f.name == lowest.name).unwrap_or(0);
        push(alerts, "morale", "民情", format!("民心 {:.0}，{}信任 {:.0}", city.morale, lowest.name, lowest.value),
            "民心低于 35 且任一方信任低于 12 会提前民变。先听最低的一方，再查救济或能兑现的承诺。".into(),
            Action::Council(side), night, danger);
    }
    if city.pop < city.pop0 * 0.50 {
        push(alerts, "population", "户口", "在城人口接近失守线".into(),
            format!("初时有 {:.0} 口，现余 {:.0} 口。低于初时 35% 会提前结报。先保口粮和病坊，并避免再溃。", city.pop0, city.pop),
            Action::Accounts, night, city.pop < city.pop0 * 0.42);
    }
    if city.civic_pressure && city.day >= 17 {
        if city.fac("河工") < 44.0 {
            push(alerts, "river-crew-trust", "五方", "河工出力不足，加筑与开渠会打折".into(),
                "试问老杜能否作保。近期本就要加筑时，验收约定堤段可以把要办的事和修复关系合成一件。".into(),
                Action::Council(4), night, city.bank_clearance(city.critical_bank()) < 0.6);
        }
        if city.fac("商贾") < 42.0 && city.market_stock <= 5.0 {
            push(alerts, "merchant-trust", "五方", "粮行不肯垫脚钱，铺面补粮更慢".into(),
                "查旧怨和欠款。按期办成一趟购粮能销约、改善关系，也能让商米同船进铺；次次只平粜会再掉粮行信任。".into(),
                Action::Council(2), night, false);
        }
    }
    if let Some((top, low, spread)) = city.power_pair() {
        push(alerts, "power", "势力", format!("{}压住{}，相差信任 {:.0}", city.factions[top].name, city.factions[low].name, spread),
            "信任相差 24 起拖累民心，偏强与偏弱的一方也可能冲突。听受压一方的诉求，再决定要不要继续给强方资源。".into(),
            Action::Council(low), night, false);
    }
    if (city.breach > 0 && city.mouth < 3 && city.bundles < city.mouth_quote().0)
        || city.bundles < 2 && city.bank_clearance(city.critical_bank()) < 1.0 {
        push(alerts, "bundles", "工料", format!("只余 {} 垛秸料", city.bundles),
            format!("初次挂缆需两垛，合龙还要一垛。{}与购粮共用渡船。", order_timing(city, watch, "buyfascines", None, night)),
            Action::Order("buyfascines", 0), night, city.breach > 0 && city.mouth < 3);
    }
    let cash_floor = city.order_silver("medicine").max(city.order_silver("dike")) + city.order_silver("inspect");
    if city.silver < cash_floor + 120.0 {
        push(alerts, "cash", "库银", format!("库银只余 {:.0} 两", city.silver),
            format!("留足约 {:.0} 两，才能保住巡堤和一项紧急加筑或施药。先核账，粮行闭市时商税还会少。", cash_floor),
            Action::Accounts, night, city.silver < cash_floor);
    }
    if city.labor < 20.0 && (city.bank_clearance(city.critical_bank()) < 0.9 || story.arrears()) {
        push(alerts, "crew", "夫役", format!("仅 {} 名夫役可调", city.labor.round()),
            "加筑需 20 人。先查占班何时回来、有无欠工钱。再征夫会伤农户信任，可能招致抗役。".into(),
            Action::Accounts, night, city.labor < 12.0);
    }
}

pub fn collect(city: &City, watch: &Watch, desk: &Desk, accords: &Accords, story: &Story, gate_ready: bool) -> Vec<Alert> {
    let mut alerts = Vec::new();
    project_river(city, watch, &mut alerts);
    essentials(city, watch, desk, accords, &mut alerts);
    governance(city, watch, accords, story, gate_ready, &mut alerts);
    alerts.sort_by_key(|alert| (!alert.urgent, alert.due));
    alerts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Kind;

    fn alerts(city: &City, watch: &Watch, desk: &Desk) -> Vec<Alert> {
        collect(city, watch, desk, &Accords::default(), &Story::default(), false)
    }

    #[test]
    fn patrol_uses_the_shift_once_unless_water_turns_urgent() {
        let mut city = City::new(42);
        city.day = 2;
        city.report = 0;
        city.sections[2].wet = 63.0;
        city.sections[2].dike = city.pressure(2) + 0.60;
        let mut watch = Watch::new();
        watch.time = 24 + 8;
        let desk = Desk::default();
        let has_routine = |city: &City, watch: &Watch| alerts(city, watch, &desk).iter()
            .any(|a| a.key == "bank-2" && matches!(a.action, Action::Order("inspect", _)) && !a.urgent);
        assert!(has_routine(&city, &watch));
        let order = city.issue_order("inspect", None).unwrap();
        watch.issue(Lane::Dike, 2, Work::Order(order));
        assert!(!has_routine(&city, &watch));
        assert!(watch.tick().is_empty());
        assert_eq!(watch.tick().len(), 1);
        city.finish_order(order);
        assert_eq!(city.last_inspect, city.day);
        city.water += 0.70;
        assert!(alerts(&city, &watch, &desk).iter().any(|a| a.key == "bank-2" && a.urgent));
    }

    #[test]
    fn arriving_grain_changes_the_warning_before_the_same_nightly_deadline() {
        let mut city = City::new(42);
        city.day = 35;
        city.grain = 250.0;
        let mut watch = Watch::new();
        watch.time = 34 * 24 + 6;
        let desk = Desk::default();
        let before = alerts(&city, &watch, &desk);
        let alert = before.iter().find(|a| a.key == "grain").unwrap();
        assert!(alert.urgent && alert.due == 35 * 24);
        assert!(alert.detail.contains("饿殍") && alert.detail.contains("8 小时"));
        let order = city.issue_order("buygrain", None).unwrap();
        watch.issue(Lane::Boat, watch::spec("buygrain").hours, Work::Order(order));
        assert!(alerts(&city, &watch, &desk).iter().all(|a| a.key != "grain"));
        watch.jobs[0].due = 35 * 24 + 1;
        let late = alerts(&city, &watch, &desk);
        assert!(late.iter().find(|a| a.key == "grain").unwrap().detail.contains("赶不上这一轮"));
    }

    #[test]
    fn reported_pulse_warns_before_the_bank_is_overtopped() {
        let mut city = City::new(42);
        city.day = 35;
        city.report = 3;
        city.crests = vec![(9, 0.70)];
        let mut watch = Watch::new();
        watch.time = 34 * 24 + 6;
        assert!(city.bank_clearance(2) > 0.0);
        let notices = alerts(&city, &watch, &Desk::default());
        let eastern = notices.iter().find(|a| a.key == "bank-2").unwrap();
        assert!(eastern.urgent && eastern.title.contains("3 小时内可能漫顶"));
        assert!(eastern.detail.contains("赶不上这一轮"));
        assert!(matches!(eastern.action, Action::River));
    }

    #[test]
    fn buying_grain_and_medicine_compete_for_tomorrows_money() {
        let mut city = City::new(42);
        city.day = 35;
        city.silver = 900.0;
        city.grain = 300.0;
        city.price = 0.56;
        city.plague = 52.0;
        city.clinic_waiting = 40;
        city.polity.market_closed = 37;
        let mut watch = Watch::new();
        watch.time = 34 * 24 + 6;
        let warnings = alerts(&city, &watch, &Desk::default());
        let budget = warnings.iter().find(|a| a.key == "relief-budget").unwrap();
        assert!(budget.urgent);
        assert!(budget.detail.contains("差") && budget.detail.contains("压低商税"));
        assert_eq!(city.silver, 900.0);
    }

    #[test]
    fn second_overload_night_causes_damage_and_treatment_avoids_it() {
        let mut city = City::new(42);
        city.day = 31;
        city.sheltered = 4_900.0;
        city.clinic_waiting = 27;
        city.clinic_overload_nights = 1;
        let mut watch = Watch::new();
        watch.time = 30 * 24 + 6;
        let desk = Desk::default();
        let before = alerts(&city, &watch, &desk);
        let warning = before.iter().find(|a| a.key == "clinic").unwrap();
        assert!(warning.urgent && warning.due == 31 * 24 && warning.title.contains("延误"));
        let untended = project_nights(&city, &watch, &desk, &Accords::default());
        let order = city.issue_order("medicine", None).unwrap();
        watch.issue(Lane::Office, watch::spec("medicine").hours, Work::Order(order));
        let treated = project_nights(&city, &watch, &desk, &Accords::default());
        assert!(untended[0].delayed && !treated[0].delayed);
        watch.jobs.clear();
        let (news, _) = city.settle_day();
        assert!(news.iter().any(|m| m.kind == Kind::Bad && m.bulletin.is_some_and(|(_, title)| title == "病坊延误")));
        assert!((city.plague - untended[0].plague).abs() < 1e-9);
    }

    #[test]
    fn selling_grain_before_the_third_short_night_removes_the_crowd_prediction() {
        let mut city = City::new(42);
        city.day = 35;
        city.basin = 3.0;
        city.rain = 0.72;
        city.market_stock = 0.4;
        city.market_shortage_nights = 2;
        city.price = 0.56;
        let mut watch = Watch::new();
        watch.time = 34 * 24 + 18;
        let desk = Desk::default();
        let risk = alerts(&city, &watch, &desk);
        assert!(risk.iter().any(|a| a.key == "market" && a.title.contains("聚众") && a.urgent));
        let ticket = city.issue_order("granary", None).unwrap();
        watch.issue(Lane::Office, 3, Work::Order(ticket));
        assert!(!project_nights(&city, &watch, &desk, &Accords::default())[0].crowd);
    }
}
