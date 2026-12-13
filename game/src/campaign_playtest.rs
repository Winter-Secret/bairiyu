//! Drives the actual browser campaign through the same action handlers as the controls.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

fn choose_event(app: &App, event: &events::EventDef, style: &str) -> usize {
    if event.id == events::STRATEGY_BRIEFING.id {
        let favored = match style { "shelter" => 0, "canal" => 1, _ => 2 };
        if events::option_lack(&app.city, event, favored, &app.watch).is_none() {
            return favored;
        }
    }
    (0..event.opts.len()).filter(|&i| events::option_lack(&app.city, event, i, &app.watch).is_none())
        .max_by(|&i, &j| {
            let score = |i: usize| {
                let option = &event.opts[i];
                let d = option.d;
                let city = &app.city;
                d.silver * if city.silver < 650.0 { 0.034 } else { 0.013 }
                    + d.grain * if city.grain < city.daily_grain_need() * 18.0 { 0.028 } else { 0.004 }
                    + d.morale * if city.morale < 62.0 { 2.0 } else { 0.85 }
                    + d.court * if city.court < 52.0 { 1.9 } else { 0.6 }
                    - d.plague * if city.plague > 25.0 { 2.0 } else { 0.65 }
                    - d.water * 20.0 + d.dike * 20.0 + d.pop_pct * 450.0
                    + option.fac.iter().map(|(name, change)| *change * if city.fac(name) < 40.0 { 1.2 } else { 0.38 }).sum::<f64>()
            };
            score(i).total_cmp(&score(j))
        }).unwrap_or(event.opts.len())
}

fn send(app: &Rc<RefCell<App>>, order: &str, place: usize, bank: Option<usize>) -> bool {
    {
        let a = app.borrow();
        if a.city.can_order(order).is_err() || a.watch.busy(watch::spec(order).lane) { return false; }
    }
    if let Some(bank) = bank { handle_action(app, "field-dike", "guide", bank, 0.0); }
    else { handle_action(app, "guide-order", order, place, 0.0); }
    let before = app.borrow().city.ap;
    handle_action(app, "order-stamp", "", 0, 0.0);
    handle_action(app, "order-cancel", "", 0, 0.0);
    app.borrow().city.ap < before
}

struct Run {
    seed: u32,
    day: u32,
    outcome: String,
    first: BTreeMap<String, u32>,
    samples: Vec<AlertSample>,
    seen: Vec<String>,
    topics: Vec<(&'static str, u32)>,
    trace: String,
}

#[derive(Default, Clone, Copy)]
struct AlertSample {
    total: u32,
    urgent: u32,
    balanced: u32,
    legacy_balanced: u32,
    bank_balanced: u32,
    bank: u32,
    bank_urgent: u32,
}

fn play(app: &Rc<RefCell<App>>, seed: u32, style: &str, until: Option<u32>) -> Run {
    use watch::Lane;
    ui::suppress_replay_render(true);
    app.borrow_mut().start_run(Some(seed), true, true, true, true);
    let old_labor_rules = ["-v5", "-v6", "-v7", "-v8", "-v10", "-v11"].iter().any(|suffix| style.ends_with(suffix));
    if old_labor_rules { app.borrow_mut().city.labor_petitions = false; }
    let style = if let Some(original) = style.strip_suffix("-v11") {
        original
    } else if let Some(original) = style.strip_suffix("-v10") {
        app.borrow_mut().city.livelihood_balance = false;
        original
    } else if let Some(original) = style.strip_suffix("-v5") {
        let mut a = app.borrow_mut();
        a.city.civic_pressure = false;
        a.city.river_relief_balance = false;
        a.city.livelihood_balance = false;
        a.city.livelihood_watch = false;
        a.city.midseason_relief = false;
        a.city.clinic_pressure_enabled = false;
        original
    } else if let Some(original) = style.strip_suffix("-v6") {
        let mut a = app.borrow_mut();
        a.city.civic_pressure = false;
        a.city.river_relief_balance = false;
        a.city.livelihood_balance = false;
        a.city.midseason_relief = false;
        a.city.clinic_pressure_enabled = false;
        original
    } else if let Some(original) = style.strip_suffix("-v7") {
        let mut a = app.borrow_mut();
        a.city.civic_pressure = false;
        a.city.river_relief_balance = false;
        a.city.livelihood_balance = false;
        a.city.clinic_pressure_enabled = false;
        original
    } else if let Some(original) = style.strip_suffix("-v8") {
        let mut a = app.borrow_mut();
        a.city.civic_pressure = false;
        a.city.river_relief_balance = false;
        a.city.livelihood_balance = false;
        original
    } else { style };
    let civic = style.ends_with("-civic");
    let style = style.strip_suffix("-civic").unwrap_or(style);
    let neglect = style.ends_with("-neglect");
    let style = style.strip_suffix("-neglect").unwrap_or(style);
    let care = style.ends_with("-care");
    let style = style.strip_suffix("-care").unwrap_or(style);
    let mut commands = Vec::new();
    let mut checkpoints = Vec::new();
    let mut max_price = 0.0f64;
    let mut max_court = 0.0f64;
    let mut max_plague = 0.0f64;
    let mut max_waiting = 0;
    let mut min_stock = 10.0f64;
    let mut min_merchant = 100.0f64;
    let mut min_river_workers = 100.0f64;
    let mut first = BTreeMap::<String, u32>::new();
    let mut saw_case = [false; 34];
    let mut done_case = [false; 34];
    let mut read_receipts = 0;
    let mut warning_times = BTreeMap::new();
    let mut samples = Vec::new();
    let mut seen_keys = BTreeSet::new();
    let mut topic_samples: BTreeMap<&'static str, u32> = BTreeMap::new();
    let cohort = matches!(style, "steady" | "shelter" | "canal" | "reactive" | "press");
    for _ in 0..4200 {
        let (phase, day, hour) = {
            let a = app.borrow();
            (a.phase, a.city.day, a.watch.hour())
        };
        {
            let a = app.borrow();
            max_price = max_price.max(a.city.price);
            max_court = max_court.max(a.city.court);
            max_plague = max_plague.max(a.city.plague);
            let c = &a.city;
            max_waiting = max_waiting.max(c.clinic_waiting);
            min_stock = min_stock.min(c.market_stock);
            min_merchant = min_merchant.min(c.fac("商贾"));
            min_river_workers = min_river_workers.min(c.fac("河工"));
            for (key, reached) in [
                ("米价≥0.58", c.price >= 0.58), ("米价≥0.68", c.price >= 0.68),
                ("米价≥0.70", c.price >= 0.70), ("米价≥0.72", c.price >= 0.72),
                ("米价≥0.80", c.price >= 0.80), ("朝誉≥76", c.court >= 76.0),
                ("疫势≥12", c.plague >= 12.0), ("疫势≥15", c.plague >= 15.0), ("疫势≥25", c.plague >= 25.0),
                ("疫势>48", c.plague > 48.0), ("疫势>60", c.plague > 60.0),
                ("病坊待诊≥10", c.clinic_waiting >= crate::game::CLINIC_WATCH_COUNT),
                ("病坊待诊≥26", c.clinic_waiting >= crate::game::CLINIC_OVERLOAD_COUNT),
                ("到达第73日", day >= 73), ("到达第100日", day == 100),
                ("定备汛方略", c.strategy > 0), ("挂缆生效", c.mouth >= 1),
                ("验漏生效", c.mouth >= 2), ("合龙完成", c.mouth == 3),
                ("邻县来函", c.neighbors.pending() > 0),
                ("守约", a.accords.kept > 0), ("失约", a.accords.broken > 0),
                ("主仓点验", a.desk.counted > 0), ("高仓有粮", a.desk.reserve > 0.0),
                ("粥棚走访", a.desk.visited > 0), ("急粥办成", a.desk.relieved > 0),
                ("分棚办成", a.desk.separated > 0),
                ("讨商贾人情", c.favor_of("商贾") < 1),
            ] {
                if reached { first.entry(key.into()).or_insert(day); }
            }
            if let Some(item) = c.polity.ultimatum {
                let key = ["士绅商贾联呈", "农户河工联呈", "棚户粮行联呈"][item.kind as usize];
                first.entry(key.into()).or_insert(item.formed);
            }
            for case in story::CASES {
                let i = case.id - 1;
                let state = a.story.state(case);
                if !saw_case[i] && !matches!(state, Status::Dormant) {
                    saw_case[i] = true;
                    first.insert(format!("案{:02}·见", case.id), day);
                }
                if !done_case[i] && matches!(state, Status::Done(_)) {
                    done_case[i] = true;
                    first.insert(format!("案{:02}·结", case.id), day);
                }
            }
            for receipt in &a.receipts[read_receipts.min(a.receipts.len())..] {
                let key = match receipt.title {
                    "两方联呈" | "同盟如期待复" | "粮行罢市" | "堤工抗役" | "粮行遭抢"
                    | "疫势及市" | "米行聚众" | "病坊急报" | "粮价预警" | "病坊人多" | "河堤决口" | "洪峰抵城"
                    | "市粮断供" | "米价转涨" | "病坊积压" | "病坊延误" | "仓粮告罄"
                    | "粮行搭船米到铺" | "病坊拖累点役" => receipt.title,
                    _ => continue,
                };
                let filed_day = if receipt.time % 24 == 0 && receipt.time > 0 && key != "洪峰抵城" {
                    receipt.time / 24
                } else { receipt.time / 24 + 1 };
                first.entry(key.into()).or_insert(filed_day);
                let risk_key = match key {
                    "米行聚众" => Some("market".into()),
                    "病坊延误" | "病坊拖累点役" => Some("clinic".into()),
                    "市粮断供" | "米价转涨" => Some("market".into()),
                    "仓粮告罄" => Some("grain".into()),
                    "河堤决口" => Some(format!("bank-{}", c.breach_sec)),
                    _ => None,
                };
                if let Some(key_id) = risk_key {
                    if let Some(&seen) = warning_times.get(&key_id).filter(|&&seen| seen < receipt.time) {
                        first.entry(format!("先见预警·{key}")).or_insert(filed_day);
                        first.entry(format!("首报提前小时·{key}")).or_insert(receipt.time - seen);
                    }
                }
            }
            read_receipts = a.receipts.len();
            if cohort && phase == Phase::Plan && hour % 6 == 0 {
                let mut sample = AlertSample::default();
                let mut seen_topics = BTreeSet::new();
                let alerts = crate::risk::collect(c, &a.watch, &a.desk, &a.accords, &a.story, a.gate_ready);
                let river_pick = crate::risk::preventive_bank(c, &alerts);
                for alert in &alerts {
                    let balanced = crate::risk::balanced(alert, river_pick, &a.watch);
                    sample.total += 1;
                    if alert.urgent { sample.urgent += 1; }
                    if balanced { sample.balanced += 1; }
                    if alert.urgent || alert.topic == "备办" && alert.key != "opportunity-report" || alert.key == "shelter-food" {
                        sample.legacy_balanced += 1;
                    }
                    if alert.key.starts_with("bank-") {
                        sample.bank += 1;
                        if balanced { sample.bank_balanced += 1; }
                        if alert.urgent { sample.bank_urgent += 1; }
                    }
                    warning_times.entry(alert.key.clone()).or_insert(a.watch.time);
                    seen_keys.insert(alert.key.clone());
                    seen_topics.insert(alert.topic);
                }
                for topic in seen_topics { *topic_samples.entry(topic).or_default() += 1; }
                samples.push(sample);
            }
        }
        if phase == Phase::Over || until.is_some_and(|end| day >= end && hour >= 6 && phase == Phase::Plan) { break; }
        if phase == Phase::Event {
            let (id, i) = {
                let a = app.borrow();
                let event = a.pending.unwrap();
                let choice = if style == "idle" {
                    (0..event.opts.len()).filter(|&i| events::option_lack(&a.city, event, i, &a.watch).is_none())
                        .max_by(|&i, &j| event.opts[i].d.silver.total_cmp(&event.opts[j].d.silver))
                        .unwrap_or(event.opts.len())
                } else { choose_event(&a, event, style) };
                (event.id, choice)
            };
            first.entry(format!("事件·{id}")).or_insert(day);
            if id.starts_with("power_") { first.entry("势倾事件".into()).or_insert(day); }
            if matches!(id, "gentry_close" | "farmer_flee" | "merchant_gouge" | "refugee_mob" | "labor_strike") {
                first.entry("单方离心事件".into()).or_insert(day);
            }
            handle_action(app, "dlgskip", "", 0, 0.0);
            handle_action(app, "opt", "", i, 0.0);
            commands.push(format!("{day:03}/{hour:02} {id} {i}"));
            continue;
        }
        if phase == Phase::Gate {
            first.entry("南门抢险".into()).or_insert(day);
            if hour == 17 && style != "idle" {
                for i in [0, 2, 1] { handle_action(app, "gate-place", "", i, 0.0); }
            }
            if hour == 18 && style != "idle" { handle_action(app, "gate-place", "", 1, 0.0); }
            if app.borrow().gate.as_ref().is_some_and(|gate| gate.finished) {
                {
                    let a = app.borrow();
                    let gate = a.gate.as_ref().unwrap();
                    if gate.ready { first.entry("南门备砖".into()).or_insert(day); }
                    if gate.bricks && !gate.door_flooded && gate.saved == 18 {
                        first.entry("南门封门且救齐".into()).or_insert(day);
                    }
                    commands.push(format!("{day:03}/{hour:02} 南门结报 备砖={} 封门={} 获救={}", gate.ready, gate.bricks && !gate.door_flooded, gate.saved));
                }
                handle_action(app, "gate-end", "", 0, 0.0);
            } else { app.borrow_mut().step_hour(0.0); }
            continue;
        }
        if style == "idle" { app.borrow_mut().step_hour(0.0); continue; }
        if hour == 6 && ([1, 7, 12, 25, 50, 75, 90, 100].contains(&day)) {
            let a = app.borrow();
            let c = &a.city;
            checkpoints.push(format!("第{day}日 银{:.0} 粮{:.0} 民心{:.0} 朝誉{:.0} 最小堤顶余量{:.1}尺",
                c.silver, c.grain, c.morale, c.court, c.bank_clearance(c.critical_bank()) * 10.0));
        }
        let case = { let a = app.borrow(); story::CASES.iter().filter_map(|case| {
            if let Status::Open { due } = a.story.state(case) { Some((due, case)) } else { None }
        }).min_by_key(|(due, _)| *due).map(|(_, case)| case) };
        if let Some(case) = case {
            handle_action(app, "county-open", "", case.id, 0.0);
            handle_action(app, "county-inspect", "", case.id, 0.0);
            let option = {
                let a = app.borrow();
                [0, 2, 1].into_iter().find(|&i| a.story.lack(case, i, &a.city, &a.watch).is_none())
            };
            if let Some(i) = option {
                handle_action(app, "county-choose", &case.id.to_string(), i, 0.0);
                commands.push(format!("{day:03}/{hour:02} 案{} {}", case.id, case.options[i].label));
            } else {
                handle_action(app, "county-close", "", 0, 0.0);
            }
        }
        if day >= 2 && app.borrow().strategy_ready() {
            handle_action(app, "strategy-open", "", 0, 0.0);
            if app.borrow().phase == Phase::Event { continue; }
        }
        if day == 12 && hour == 8 { handle_action(app, "gate-prep", "", 0, 0.0); }
        if cohort && hour == 10 {
            let i = {
                let a = app.borrow();
                a.city.neighbors.list.iter().enumerate().filter_map(|(i, n)| n.ask.map(|ask| (ask.due, i)))
                    .min().filter(|(due, _)| *due <= day + 2).map(|(_, i)| i)
            };
            if let Some(i) = i {
                handle_action(app, "neighbors", "", 0, 0.0);
                handle_action(app, "nb-half", "", i, 0.0);
                handle_action(app, "nb-close", "", 0, 0.0);
            }
        }
        if civic && (6..18).contains(&hour) {
            use magistrate::Task;
            let personal = {
                let a = app.borrow();
                if a.watch.busy(Lane::Magistrate) { None }
                else if (2..=6).contains(&day) && a.desk.counted == 0 { Some(Task::CountGrain) }
                else if day >= 3 && (a.desk.visited == 0 || a.desk.needs_shelter_recheck(&a.city)) { Some(Task::VisitShelter) }
                else { None }
            };
            if let Some(task) = personal {
                handle_action(app, "guide-personal", task.action_id(), task.place() as usize, 0.0);
                handle_action(app, "field-check", task.action_id(), 0, 0.0);
            }
            let field = {
                let a = app.borrow();
                [Task::StoreGrain, Task::SplitQueue, Task::ServePorridge].into_iter().find(|&task| {
                    let needed = match task {
                        Task::StoreGrain => day <= 10 && a.desk.reserve == 0.0,
                        Task::SplitQueue => a.city.clinic_waiting >= 8 && a.city.shelter_queues_until() <= day,
                        Task::ServePorridge => !a.city.porridge_relief_active() && a.city.morale < 66.0,
                        _ => false,
                    };
                    needed && a.watch.field_lack(task, &a.city, &a.desk).is_none()
                })
            };
            if let Some(task) = field {
                handle_action(app, "field-guide", task.action_id(), 0, 0.0);
                handle_action(app, "order-stamp", "", 0, 0.0);
            }
            let merchant_accord = {
                let a = app.borrow();
                (4..=10).contains(&day) && a.accords.kept + a.accords.broken == 0
                    && !a.watch.busy(Lane::Boat) && a.city.can_order("buyfascines").is_ok()
                    && a.accords.unavailable(&a.city, 2).is_none()
            };
            if merchant_accord {
                handle_action(app, "council", "", 2, 0.0);
                handle_action(app, "accord-sign", "", 0, 0.0);
                handle_action(app, "council-close", "", 0, 0.0);
                send(app, "buyfascines", 0, None);
            }
        }
        if hour >= 6 && hour < 21 {
            let (bank, room, wet, water, silver, grain, need, price, morale, plague, open, bundles, court, upcoming, report) = {
                let a = app.borrow();
                let c = &a.city;
                let k = c.critical_bank();
                (k, c.bank_clearance(k), c.wet, c.water, c.silver, c.grain, c.daily_grain_need(),
                    c.price, c.morale, c.plague, c.breach > 0 && c.river_decided && c.mouth < 3, c.bundles,
                    c.court, c.crest_outlook(hour).filter(|crest| crest.days <= 1).map_or(0.0, |crest| crest.rise), c.report)
            };
            let medicine_at = match style { "shelter" => 18.0, "reactive" => 34.0, _ => 21.0 };
            let grain_at = match style { "shelter" => 18.0, "reactive" => 10.0, _ => 15.0 };
            let dike_at = if style == "reactive" { 0.56 } else { 1.03 };
            let press = style == "press" && day >= 24 && day <= 63 && hour == 7 && day % 2 == 0
                && app.borrow().city.fac("农户") >= 23.0;
            let (market_stock, clinic_waiting, split) = {
                let a = app.borrow();
                let c = &a.city;
                (c.market_stock, c.clinic_waiting, c.midseason_relief && care && !neglect && c.clinic_waiting >= 8
                    && c.shelter_queues_until() <= day
                    && (c.shelter_is_crowded() || c.flood > 0.0 || c.clinic_weather_load(day) > 0))
            };
            if split {
                let task = magistrate::Task::SplitQueue;
                let plan = {
                    let a = app.borrow();
                    hour == 8 && !a.watch.busy(Lane::Magistrate)
                        && a.desk.unavailable(magistrate::Task::VisitShelter, &a.city).is_none()
                        && (a.city.civic_pressure || a.city.day % 3 == 2)
                };
                if plan { handle_action(app, "guide-personal", "visit", 2, 0.0); handle_action(app, "field-check", "visit", 0, 0.0); }
                let can_issue = {
                    let a = app.borrow();
                    a.city.ap > 0 && !a.watch.busy(Lane::Office) && a.desk.unavailable(task, &a.city).is_none()
                };
                if can_issue {
                    handle_action(app, "field-guide", "queue", 0, 0.0);
                    let ap = app.borrow().city.ap;
                    handle_action(app, "order-stamp", "", 0, 0.0);
                    handle_action(app, "order-cancel", "", 0, 0.0);
                    if app.borrow().city.ap < ap {
                        commands.push(format!("{day:03}/{hour:02} 分棚错队"));
                        first.entry("分棚错队落签".into()).or_insert(day);
                    }
                }
            }
            if care && !neglect && app.borrow().city.civic_pressure && hour == 7 && day >= 17 {
                let able = {
                    let a = app.borrow();
                    a.city.grain < need * 24.0 && market_stock <= 5.0 && !a.watch.busy(Lane::Boat)
                        && a.city.ap > 0 && a.city.silver + 260.0 >= a.city.buy_cost()
                        && a.accords.unavailable(&a.city, 2).is_none()
                };
                if able {
                    handle_action(app, "council", "", 2, 0.0);
                    handle_action(app, "accord-sign", "", 0, 0.0);
                    handle_action(app, "council-close", "", 0, 0.0);
                    if send(app, "buygrain", 2, None) { commands.push(format!("{day:03}/{hour:02} 商约与购粮同发")); }
                }
            }
            let options = [
                (!neglect && (plague >= medicine_at || care && clinic_waiting >= 19), "medicine", 2, None),
                (style == "shelter" && day >= 9 && day != 12 && hour == 7 && !app.borrow().city.evacuated,
                    "relocate", 0, None),
                ((grain < need * grain_at || care && market_stock <= 5.0 && grain < need * 22.0)
                    && silver > 1050.0,
                    "buygrain", 2, None),
                (!neglect && grain > need * 19.0 && (care && market_stock <= 3.0
                    || price > 0.48 && (morale < 68.0 || silver < 1300.0)), "granary", 2, None),
                (!neglect && care && market_stock <= crate::game::MARKET_EMPTY_STOCK && grain <= need * 19.0
                    && !app.borrow().city.porridge_relief_active()
                    && grain > need * 7.0 && morale < 77.0, "porridge", 2, None),
                ((court < 48.0 || style == "court" && day >= 26 && court < 79.0) && grain > need * 17.0 + 900.0, "tribute", 1, None),
                (court >= 65.0 && (silver < 1150.0 || grain < need * 18.0), "relief", 1, None),
                (open && bundles < 2, "buyfascines", 0, None),
                (morale < 58.0 && silver > 270.0, "sacrifice", 2, None),
                (press, "conscript", 1, None),
                (water >= if style == "canal" { 5.7 } else { 6.2 } && room - upcoming < 0.9 && silver > 650.0,
                    "canal", 0, None),
                (open && room < 0.6 && silver > 600.0, "canal", 0, None),
                ((wet > 28.0 && room - upcoming < 1.4) || (day % 4 == 0 && hour == 6 && silver > 480.0 && !open), "inspect", 0, None),
                (room - upcoming < dike_at && !(day == 12 && hour < 8), "dike", 0, Some(bank)),
                (report == 0 && [5, 19, 33, 50, 66, 81, 92].contains(&day), "report", 1, None),
            ];
            for (needed, id, place, bank) in options {
                if needed && send(app, id, place, bank) { commands.push(format!("{day:03}/{hour:02} {id} {bank:?}")); }
            }
            if open && !app.borrow().watch.busy(Lane::Dike) { handle_action(app, "mouth-work", "", 0, 0.0); }
        }
        app.borrow_mut().step_hour(0.0);
    }
    let a = app.borrow();
    let c = &a.city;
    let ending = c.ending.as_ref().map(|e| e.title.as_str()).unwrap_or("未结报");
    let cases = story::CASES.iter().filter(|case| !matches!(a.story.state(case), Status::Dormant))
        .map(|case| case.id.to_string()).collect::<Vec<_>>().join(",");
    let trace = format!("种子 {seed}｜第{}日｜{}｜{}次决口｜在城 {:.0}｜民心 {:.0}｜朝誉 {:.0}｜银 {:.0}｜粮 {:.0}\n案件 {cases}\n峰值 米价 {max_price:.2} 朝誉 {max_court:.0} 疫势 {max_plague:.1} 待诊 {max_waiting}｜低点 市粮 {min_stock:.1} 商贾 {min_merchant:.0} 河工 {min_river_workers:.0}\n{}\n{}",
        c.day, ending, c.breach, c.pop, c.morale, c.court, c.silver, c.grain, checkpoints.join("\n"), commands.join("\n"));
    let trace = format!("{trace}\n首见与预警 {first:?}");
    Run { seed, day: c.day, outcome: ending.into(), first, samples, seen: seen_keys.into_iter().collect(),
        topics: topic_samples.into_iter().collect(), trace }
}

fn alerts_report(app: &Rc<RefCell<App>>, style: &str, start: u32, count: u32) -> String {
    let mut runs = 0u32;
    let mut samples = 0u64;
    let mut total = 0u64;
    let mut urgent = 0u64;
    let mut balanced = 0u64;
    let mut legacy_balanced = 0u64;
    let mut legacy_bank_visible = 0u64;
    let mut bank = 0u64;
    let mut bank_urgent = 0u64;
    let mut with_any = 0u64;
    let mut with_bank = 0u64;
    let mut with_bank_visible = 0u64;
    let mut balanced_zero = 0u64;
    let mut balanced_hist = [0u64; 4];
    let mut seen_runs: BTreeMap<String, u32> = BTreeMap::new();
    let mut topic_counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut days = 0u64;
    for index in start..start + count {
        let seed = index.wrapping_mul(0x9e37_79b9).rotate_left(13) ^ 0xc078_4561;
        let run = play(app, seed, style, None);
        runs += 1;
        days += u64::from(run.day);
        for key in &run.seen { *seen_runs.entry(key.clone()).or_default() += 1; }
        for (topic, count) in &run.topics { *topic_counts.entry((*topic).to_string()).or_default() += u64::from(*count); }
        for sample in &run.samples {
            samples += 1;
            total += u64::from(sample.total);
            urgent += u64::from(sample.urgent);
            balanced += u64::from(sample.balanced);
            legacy_balanced += u64::from(sample.legacy_balanced);
            if sample.bank_urgent > 0 { legacy_bank_visible += 1; }
            bank += u64::from(sample.bank);
            bank_urgent += u64::from(sample.bank_urgent);
            if sample.total > 0 { with_any += 1; }
            if sample.bank > 0 { with_bank += 1; }
            if sample.bank_balanced > 0 { with_bank_visible += 1; }
            if sample.balanced == 0 { balanced_zero += 1; }
            balanced_hist[(sample.balanced.min(3)) as usize] += 1;
        }
    }
    let pct = |value: u64| if samples == 0 { 0.0 } else { value as f64 * 100.0 / samples as f64 };
    let per = |value: u64| if samples == 0 { 0.0 } else { value as f64 / samples as f64 };
    let mut rows: Vec<(String, u32)> = seen_runs.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut out = vec![
        format!("{style},{start},{count}｜{runs} 局，平均 {:.1} 日，{} 个采样（每 6 小时）",
            days as f64 / f64::from(runs.max(1)), samples),
        format!("每条采样：全部 {:.2} 条，紧迫 {:.2} 条，适中档可见 {:.2} 条，堤防 {:.2} 条（急 {:.2}）",
            per(total), per(urgent), per(balanced), per(bank), per(bank_urgent)),
        format!("适中档可见为 0 的采样 {:.1}%（0 条 {}，1 条 {:.1}%，2 条 {:.1}%，3+ 条 {:.1}%）",
            pct(balanced_zero), balanced_hist[0], pct(balanced_hist[1]), pct(balanced_hist[2]), pct(balanced_hist[3])),
        format!("有任意预警 {:.1}%；有堤防预警 {:.1}%；堤防且适中档可见 {:.1}%",
            pct(with_any), pct(with_bank), pct(with_bank_visible)),
        format!("同盘面旧过滤适中 {:.2} 条/采样 → 新过滤 {:.2}；至少一条具体堤段主动显示 {:.1}% → {:.1}%",
            per(legacy_balanced), per(balanced), pct(legacy_bank_visible), pct(with_bank_visible)),
        "主题出现采样占比：".into(),
    ];
    let mut topics: Vec<(String, u64)> = topic_counts.into_iter().collect();
    topics.sort_by(|a, b| b.1.cmp(&a.1));
    for (topic, count) in topics { out.push(format!("{topic},{:.1}%", pct(count))); }
    out.push("预警键出现局数：".into());
    for (key, seen) in rows { out.push(format!("{key},{seen}/{runs}")); }
    out.join("\n")
}

fn cohort_report(app: &Rc<RefCell<App>>, start: u32, count: u32, style: &str) -> String {
    let mut dates = BTreeMap::<String, Vec<u32>>::new();
    let mut outcomes = BTreeMap::<String, u32>::new();
    let mut rows = vec!["seed,day,outcome,mechanism,first_day".to_string()];
    for index in start..start + count {
        let seed = index.wrapping_mul(0x9e37_79b9).rotate_left(13) ^ 0xc078_4561;
        let run = play(app, seed, style, None);
        *outcomes.entry(run.outcome.clone()).or_default() += 1;
        rows.push(format!("{},{},{},,", run.seed, run.day, run.outcome));
        for (key, day) in run.first {
            rows.push(format!("{},{},{},{},{}", run.seed, run.day, run.outcome, key, day));
            dates.entry(key).or_default().push(day);
        }
    }
    if let Some(doc) = web_sys::window().and_then(|window| window.document()) {
        let output = doc.create_element("pre").unwrap();
        output.set_id("campaign-cohort-data");
        let _ = output.set_attribute("hidden", "");
        output.set_text_content(Some(&rows.join("\n")));
        let _ = doc.body().unwrap().append_child(&output);
    }
    let mut result = vec![format!("{style},{start},{count},{outcomes:?}"),
        "mechanism,count,min,q1,median,q3,max".into()];
    for (key, days) in &mut dates {
        days.sort_unstable();
        let last = days.len() - 1;
        result.push(format!("{key},{},{},{},{},{},{}", days.len(), days[0],
            days[last / 4], days[last / 2], days[last * 3 / 4], days[last]));
    }
    result.join("\n")
}

fn review_dialogues() -> String {
    let mut city = City::new(42);
    city.bundles = 4;
    city.begin_day();
    let watch = Watch::new();
    let mut events = 0;
    let mut event_options = 0;
    let mut county_options = 0;
    let base_story = Story::default();
    let mut papers = 0;
    let mut fail = Vec::new();
    let has_text = |id: &str| ui::el(id).and_then(|n| n.text_content()).is_some_and(|t| !t.trim().is_empty());
    for ev in events::review_events() {
        let count = ev.opts.len();
        let context = crate::scene_briefs::event_context(ev.id);
        if context.0.is_empty() || context.1.is_empty()
            || crate::scene_briefs::event_actions(ev.id).is_none_or(|actions| actions.len() != count || actions.iter().any(|text| text.is_empty())) {
            fail.push(format!("{}：案由、批示或选项说明缺项", ev.id));
        }
        ui::show_event(ev, &city, &watch, &base_story, 0, &[]);
        if !has_text("m-story-trail") || !has_text("m-thread") || !has_text("m-style-name") {
            fail.push(format!("{}：开场说明或叙事线索未显示", ev.id));
        }
        ui::show_event(ev, &city, &watch, &base_story, usize::MAX - 1, &[]);
        let buttons = ui::el("m-opts").and_then(|n| n.query_selector_all(".opt").ok()).map_or(0, |n| n.length()) as usize;
        if !has_text("m-brief") || buttons < count { fail.push(format!("{}：决断或按钮未显示", ev.id)); }
        papers += usize::from(crate::scene_briefs::event_exhibits(ev.id).is_some());
        events += 1;
        event_options += count;
    }
    ui::show("modal", false);
    for case in story::CASES {
        let mut story = Story::default();
        story.open_review(case, watch.time + 48);
        story.inspect(case);
        county_ui::scene(&story, case, &city, &watch);
        let buttons = ui::el("county-case").and_then(|n| n.query_selector_all(".county-option-effect").ok()).map_or(0, |n| n.length()) as usize;
        if buttons != case.options.len() || crate::story::threads::case(case.id).is_none()
            || crate::scene_briefs::county_actions(case.id).iter().any(|text| text.is_empty()) {
            fail.push(format!("案 {}：缺批示结果", case.id));
        }
        for (index, order) in case.options.iter().enumerate() {
            let mut city = city.clone();
            let mut watch = Watch::new();
            let mut story = story.clone();
            let mut projection = story.preview(case, index, &city);
            projection.silver -= f64::from(story.silver(case, order));
            projection.grain -= f64::from(order.grain);
            if case.id == 5 && index == 0 { projection.bundles -= 1; }
            if story.start(case, index, &mut city, &mut watch).is_err() {
                fail.push(format!("案 {}：{} 无法执行", case.id, index + 1));
                continue;
            }
            for _ in 0..story.duration(case, order) { watch.tick(); }
            story.finish(case.id, index, &mut city, true);
            if !folio::decision_changes(&projection, &city).is_empty() {
                fail.push(format!("案 {}：{} 到时结果与预览不同", case.id, index + 1));
            }
        }
        county_options += case.options.len();
        papers += usize::from(crate::scene_briefs::county_exhibits(case.id).is_some());
        county_ui::close();
    }
    format!("剧幕 {events} · 选项 {event_options}\n县案 {} · 选项 {county_options}\n有并排单据的剧幕和县案 {papers}\n问题 {}\n{}", story::CASES.len(), fail.len(), fail.join("\n"))
}

fn review_order_receipts(app: &Rc<RefCell<App>>) -> String {
    ui::suppress_replay_render(true);
    let mut failures = Vec::new();
    for order in game::ORDERS {
        let scheduled = {
            let mut a = app.borrow_mut();
            a.start_run(Some(42), true, true, true, true);
            a.city.day = 35;
            a.watch.time = 34 * 24 + 7;
            a.city.clinic_waiting = 20;
            a.city.market_stock = 1.0;
            a.city.price = 0.55;
            a.city.plague = 18.0;
            a.dispatch(order.id, (order.id == "dike").then_some(2));
            a.watch.active(watch::spec(order.id).lane).and_then(|job| job.receipt.map(|index| (job.due, index)))
        };
        let Some((due, index)) = scheduled else {
            failures.push(format!("{}缺发差回执", order.name));
            continue;
        };
        let issued = {
            let a = app.borrow();
            let receipt = &a.receipts[index];
            receipt.status == "在办" && receipt.changes.iter().any(|(label, _)| *label == "可发差令")
        };
        for _ in 0..32 {
            let (time, phase) = { let a = app.borrow(); (a.watch.time, a.phase) };
            if time >= due { break; }
            if phase == Phase::Event {
                let choice = {
                    let a = app.borrow();
                    a.pending.map(|event| choose_event(&a, event, "steady"))
                };
                if let Some(choice) = choice { handle_action(app, "opt", "", choice, 0.0); }
            } else { app.borrow_mut().step_hour(0.0); }
        }
        let a = app.borrow();
        let receipt = &a.receipts[index];
        if !issued || receipt.time != due || receipt.status != "已回报"
            || receipt.dispatched.is_none() || receipt.changes.is_empty() {
            failures.push(format!("{}无法从同一张回执核对发差和办结", order.name));
        }
    }
    format!("常规差务 {} 项 · 问题 {}\n{}", game::ORDERS.len(), failures.len(), failures.join("\n"))
}

// Use the ordinary scene and button handlers after setting up comparable case histories.
fn prepare_story_chain(app: &Rc<RefCell<App>>, fixture: &str) -> Option<String> {
    let (day, open, completed) = match fixture {
        "land" => (53, &[20, 21][..], None),
        "sailing" => (53, &[21][..], Some((4, 0))),
        "addresses" => (58, &[22, 17][..], None),
        "registered" => (58, &[17][..], Some((12, 0))),
        "register-live" => (17, &[12][..], None),
        "dashboard" => (40, &[][..], None),
        "dashboard-prep" => (2, &[][..], None),
        "debt" => (53, &[21][..], Some((19, 1))),
        "wages-paid" => (85, &[30][..], Some((24, 0))),
        "wages-held" => (85, &[30][..], Some((24, 2))),
        "empty-market" | "verified-grain" => (40, &[][..], None),
        _ => return None,
    };
    {
        let mut a = app.borrow_mut();
        a.start_run(Some(42), true, false, true, true);
        if let Some((id, index)) = completed {
            let case = story::find(id).unwrap();
            let App { story, city, watch, .. } = &mut *a;
            city.day = case.start;
            watch.time = (case.start - 1) * 24 + 6;
            story.open_review(case, watch.time + 24);
            story.inspect(case);
            story.start(case, index, city, watch).unwrap();
            while watch.busy(case.options[index].lane) { watch.tick(); }
            story.finish(id, index, city, true);
        }
        a.city.day = day;
        a.watch.time = (day - 1) * 24 + 6;
        a.city.audit_day = 101;
        let due = a.watch.time + 22;
        for id in open { a.story.open_review(story::find(*id).unwrap(), due); }
        if fixture == "dashboard" {
            a.city.grain = 1_400.0;
            a.city.silver = 450.0;
            a.city.market_stock = 0.55;
            a.city.price = 0.82;
            a.city.clinic_waiting = 26;
            a.city.plague = 51.0;
            a.city.flood = 1.6;
        }
        if fixture == "empty-market" || fixture == "verified-grain" {
            a.city.market_stock = 0.25;
            a.city.price = 0.60;
            if fixture == "verified-grain" {
                events::choose(&mut a.city, events::get("xiangfu_names"), 0);
            }
            a.present(events::get("xiangfu_grain"));
        }
    }
    Some(format!("前后案核验 · {fixture}"))
}

pub fn maybe_run(app: &Rc<RefCell<App>>) {
    let Some(window) = web_sys::window() else { return; };
    let Ok(query) = window.location().search() else { return; };
    let output = if let Some(fixture) = query.strip_prefix("?campaign-story-chain=") {
        let Some(note) = prepare_story_chain(app, fixture) else { return; };
        note
    } else if query == "?campaign-scene-review=1" {
        review_dialogues()
    } else if query == "?campaign-order-receipts=1" {
        review_order_receipts(app)
    } else if let Some(input) = query.strip_prefix("?campaign-cohort=") {
        let parts: Vec<_> = input.split(',').collect();
        let [style, start, count] = parts.as_slice() else { return; };
        let (Ok(start), Ok(count)) = (start.parse::<u32>(), count.parse::<u32>()) else { return; };
        cohort_report(app, start, count.clamp(1, 100), style)
    } else if let Some(input) = query.strip_prefix("?campaign-alerts=") {
        let parts: Vec<_> = input.split(',').collect();
        let [style, start, count] = parts.as_slice() else { return; };
        let (Ok(start), Ok(count)) = (start.parse::<u32>(), count.parse::<u32>()) else { return; };
        alerts_report(app, style, start, count.clamp(1, 40))
    } else if let Some(input) = query.strip_prefix("?campaign-playtest=") {
        let (seed, style) = input.split_once('&').unwrap_or((input, ""));
        let Ok(seed) = seed.parse::<u32>() else { return; };
        let (style, until) = style.split_once('@').map_or((style, None), |(style, day)| (style, day.parse().ok()));
        play(app, seed, style, until).trace
    } else { return; };
    ui::suppress_replay_render(false);
    {
        let mut a = app.borrow_mut();
        if let Some(ending) = &a.city.ending { ui::ending(&a.city, ending, &a.accords, &a.story); }
        else {
            ui::hide_veil();
            a.running = false;
            a.dirty = true;
        }
    }
    if let Some(doc) = window.document() {
        let result = doc.create_element("pre").unwrap();
        result.set_id("campaign-playtest-result");
        result.set_text_content(Some(&output));
        let _ = doc.body().unwrap().append_child(&result);
    }
}
