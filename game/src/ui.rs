//! 界面：把状态写进 index.html 的各个区块。

use crate::accord::{Accords, SIDES};
use crate::accounts::{Accounts, Funds};
use crate::events::{self, EventDef};
use crate::magistrate::{Desk, Task};
use crate::cast::Persona;
use crate::neighbors;
use crate::gate::{self, Operation, Trip};
use crate::story::{self, Status, Story};
use crate::watch::{self, Lane, Watch, Work};
use crate::game::{fmt_n, fmt_wan, BankRisk, City, Ending, Kind, Msg, OrderDef, ORDERS, SEC_NAMES, DAYS};

thread_local! { static REPLAY_RENDER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

pub fn suppress_replay_render(suppress: bool) { REPLAY_RENDER.set(suppress); }

pub fn el(id: &str) -> Option<web_sys::Element> {
    if REPLAY_RENDER.get() { return None; }
    web_sys::window()?.document()?.get_element_by_id(id)
}

pub fn set_html(id: &str, html: &str) {
    if let Some(e) = el(id) {
        e.set_inner_html(html);
    }
}

pub fn set_text(id: &str, text: &str) {
    if let Some(e) = el(id) {
        e.set_text_content(Some(text));
    }
}

pub fn show(id: &str, visible: bool) {
    if let Some(e) = el(id) {
        let cl = e.class_list();
        let _ = if visible { cl.remove_1("hidden") } else { cl.add_1("hidden") };
    }
}

fn grain_cover(grain: f64, city: &City) -> String {
    let days = (grain / city.daily_grain_need().max(1.0)).floor();
    if grain <= 0.0 { "已无存粮".into() }
    else if days < 1.0 { "不足一日口粮".into() }
    else { format!("约 {} 日口粮", fmt_n(days)) }
}

fn account_amounts(funds: Funds) -> String {
    [
        ("库银", funds.silver, "两"),
        ("主仓", funds.grain, "石"),
        ("高仓", funds.reserve, "石"),
    ].into_iter().filter(|(_, amount, _)| amount.abs() >= 0.5)
        .map(|(name, amount, unit)| {
            let sign = if amount < 0.0 { "−" } else { "+" };
            format!("{name} {sign}{} {unit}", fmt_n(amount.abs()))
        }).collect::<Vec<_>>().join(" · ")
}

pub fn close_accounts() {
    let Some(dialog) = el("accounts-dialog").filter(|dialog| dialog.has_attribute("open")) else { return; };
    let target = wasm_bindgen::JsValue::from(dialog);
    if let Ok(method) = js_sys::Reflect::get(&target, &"close".into()) {
        use wasm_bindgen::JsCast;
        if let Ok(close) = method.dyn_into::<js_sys::Function>() { let _ = close.call0(&target); }
    }
}

pub fn set_mechanism_link(button: &web_sys::Element, node: &str, title: &str, note: &str, when: &str, kind: &str) {
    for (attribute, value) in [
        ("data-mechanism-open", node), ("data-mechanism-title", title),
        ("data-mechanism-evidence", note), ("data-mechanism-when", when), ("data-mechanism-kind", kind),
    ] {
        let _ = button.set_attribute(attribute, value);
    }
}

pub fn render_accounts(city: &City, watch: &Watch, desk: &Desk, accords: &Accords, accounts: &Accounts) {
    set_text("art-grain-cover", &grain_cover(city.grain, city));
    set_text("art-silver-buy", &format!("籴粮一船 {} 两", fmt_n(city.buy_cost())));
    let quote = crate::risk::projected_tax(city, watch, desk, accords);
    let last = accounts.latest_night();
    let last_label = last.map_or_else(|| "商税每晚入账".to_owned(), |entry|
        format!("昨夜商税 +{} 两", fmt_n(entry.posting.funds.silver)));
    set_text("tax-last-label", &last_label);
    let loss = quote.main_loss().filter(|(_, change)| change.abs() >= 5.0);
    let estimate = if city.ending.is_some() { "查看结账明细".into() } else if let Some((reason, _)) = loss {
        format!("今夜约 {} 两 · {reason}", fmt_n(quote.collected))
    } else { format!("今夜约 {} 两", fmt_n(quote.collected)) };
    set_text("tax-estimate", &estimate);
    if let Some(button) = el("tax-last") {
        let _ = button.set_attribute("data-short", if last.is_some_and(|entry| entry.posting.title == crate::accounts::SHORT_TAX) || loss.is_some() { "true" } else { "false" });
        let _ = button.set_attribute("data-tax-posted", if last.is_some_and(|entry| entry.posting.title == crate::accounts::SHORT_TAX) { "true" } else { "false" });
        if let Some(entry) = last {
            set_mechanism_link(&button, "tax", entry.posting.title, &entry.note, &crate::mechanism_links::time_label(entry.time, true), "actual");
        } else {
            set_mechanism_link(&button, "tax", "今夜商税试算", &quote.note(true), "按眼下盘面", "forecast");
        }
    }
    let alert = accounts.alert();
    show("account-alert", alert.is_some());
    if let Some(entry) = alert {
        let label = if entry.posting.is_night() {
            format!("商税短收 · 夜账实入 {} 两", fmt_n(entry.posting.funds.silver))
        }
            else { format!("{} · {}", entry.posting.title, account_amounts(entry.posting.funds)) };
        set_text("account-alert", &label);
        if let Some(button) = el("account-alert") {
            let _ = button.set_attribute("title", &label);
        }
    }
    if !el("accounts-dialog").is_some_and(|dialog| dialog.has_attribute("open")) { return; }
    set_text("accounts-balance", &format!(
        "主仓 {} 石 · 今夜需 {} 石　｜　高仓 {} 石　｜　库银 {} 两",
        fmt_n(city.grain), fmt_n(city.daily_grain_need()), fmt_n(desk.reserve), fmt_n(city.silver)
    ));
    let projected = if city.ending.is_some() { String::new() }
        else { format!("按眼下盘面估计。{}", quote.note(true)) };
    set_text("accounts-tax-estimate", &projected);
    let mut rows = String::new();
    let rows_order = accounts.focused.into_iter()
        .chain((0..accounts.entries.len()).rev().filter(|index| Some(*index) != accounts.focused));
    for index in rows_order {
        let entry = &accounts.entries[index];
        let when = if entry.posting.is_night() {
            format!("第 {} 日夜账", entry.time / 24)
        } else { format!("第 {} 日 {:02}:00", entry.time / 24 + 1, entry.time % 24) };
        let receipt = entry.receipt.map_or(String::new(), |index| format!(
            "<button type=\"button\" data-act=\"accounts-receipt\" data-i=\"{index}\">看原回执</button>"));
        let diagnosis = crate::mechanism_links::title_node(entry.posting.title).map_or_else(String::new, |node|
            crate::mechanism_links::report_link(node, entry.posting.title, &entry.note, entry.time, entry.posting.is_night(), "查本笔成因"));
        let note = if entry.note.is_empty() { String::new() } else { format!("<p>{}</p>", entry.note) };
        let effects = if entry.effects.is_empty() { String::new() } else {
            let values = entry.effects.iter().map(|(name, value)| format!("<span>{name} {value}</span>")).collect::<String>();
            format!("<details class=\"accounts-night-effects\"><summary>本夜其他结算</summary><p>{values}</p></details>")
        };
        rows.push_str(&format!(
            "<li{}><div><time>{when}</time><b>{}</b></div><strong>{}</strong>{note}{effects}{receipt}{diagnosis}</li>",
            if accounts.focused == Some(index) { " class=\"accounts-focus\"" } else { "" },
            entry.posting.title, account_amounts(entry.posting.funds)
        ));
    }
    show("accounts-empty", rows.is_empty());
    set_html("accounts-entries", &rows);
}

pub fn set_place(id: u8) {
    for i in 0..3u8 {
        if let Some(b) = el(&format!("place-{}", i)) {
            let _ = b.set_attribute("aria-pressed", if i == id { "true" } else { "false" });
        }
    }
    set_text("scene-name", ["祥符 · 河埠", "祥符 · 签押房", "祥符 · 城南街巷"][usize::from(id.min(2))]);
    set_text(
        "hint",
        match id {
            0 => "黄河水声",
            1 => "檐雨打窗",
            _ => "街巷人声",
        },
    );
}

pub fn caption(main: &str, sub: &str) {
    set_html("caption", &format!("{}{}", main, if sub.is_empty() { String::new() } else { format!("<small>{}</small>", sub) }));
    if let Some(e) = el("caption") {
        let _ = e.class_list().add_1("on");
    }
}

pub fn clear_caption() {
    if let Some(e) = el("caption") {
        let _ = e.class_list().remove_1("on");
    }
}

fn clearance_label(room: f64) -> String {
    let distance = room.abs() * 10.0;
    match room.total_cmp(&0.0) {
        std::cmp::Ordering::Less if distance < 0.05 => "漫顶不足 0.1 尺".into(),
        std::cmp::Ordering::Less => format!("漫顶 {distance:.1} 尺"),
        std::cmp::Ordering::Equal => "水齐堤顶".into(),
        _ if distance < 0.05 => "余量不足 0.1 尺".into(),
        _ => format!("余 {distance:.1} 尺"),
    }
}

fn bank_status(city: &City, bank: usize) -> &'static str {
    let room = city.bank_clearance(bank);
    if city.breach > 0 && city.breach_sec == bank && city.mouth < 3 {
        "breach"
    } else if room < 0.0 {
        "over"
    } else if room <= 0.55 {
        "close"
    } else if city.sections[bank].wet > 75.0 {
        "soaked"
    } else if matches!(city.bank_risk(bank), BankRisk::Medium | BankRisk::High) {
        "unstable"
    } else {
        "clear"
    }
}

fn bank_readings(city: &City) -> String {
    let mut html = String::from("<ul class=\"bank-readings\" aria-label=\"四段堤身浸透\">");
    for (index, name) in SEC_NAMES.iter().enumerate() {
        let wet = city.sections[index].wet.round().clamp(0.0, 100.0);
        let status = bank_status(city, index);
        html.push_str(&format!(
            r#"<li data-risk="{status}"><div class="bank-wet"><span>{name}</span>
            <div class="bank-wet-scale" role="meter" aria-label="{name}堤身浸透" aria-valuemin="0" aria-valuemax="100" aria-valuenow="{wet:.0}"><i style="--wet:{wet:.0}%"></i></div>
            <b>{wet:.0}<small>/100</small></b></div></li>"#,
        ));
    }
    html.push_str("</ul>");
    html
}

pub fn render_risks(city: &City, watch: &Watch, desk: &Desk, accords: &Accords, story: &Story, receipts: &[crate::folio::Receipt], gate_ready: bool, in_desk: bool) {
    use crate::risk::Action;
    if !in_desk {
        show("campaign-risk-board", false);
        return;
    }
    let mut alerts = crate::risk::collect(city, watch, desk, accords, story, gate_ready);
    if !watch.busy(Lane::Dike) && city.last_inspect != city.day {
        if let Some(receipt) = unanswered_river_report(watch, desk, receipts) {
            alerts.push(crate::risk::Alert { key: "river-observed".into(), topic: "堤防",
                title: "收到堤下异响夜报".into(), detail: format!("{} 先巡验堤脚，再决定是否抢修。", receipt.note),
                action: Action::Order("inspect", 0), due: watch.time + 12, urgent: false });
        }
    }
    if desk.needs_shelter_recheck(city) && !alerts.iter().any(|alert| alert.key == "clinic") {
        alerts.push(crate::risk::Alert { key: "shelter-observed".into(), topic: "安置",
            title: "赈棚有变化，宜再核验".into(), detail: "积水或高地安置人数增加。走访可查谁没领到粮、哪处队伍太挤。".into(),
            action: Action::Field(Task::VisitShelter), due: watch.time + 18, urgent: false });
    }
    if city.day <= 12 {
        let opening = if city.day >= 2 && desk.counted == 0 && !watch.busy(Lane::Magistrate) {
            Some(("opening-grain", "把主仓盘清，才能留高仓口粮", "点仓一小时，由你亲办，河工可以照常干活。点过后才可移三百石到高仓。", Action::Field(Task::CountGrain)))
        } else if desk.counted == city.day && desk.reserve == 0.0 && watch.field_lack(Task::StoreGrain, city, desk).is_none() {
            Some(("opening-reserve", "给可能受淹的主仓留条后路", "差房两小时可把三百石移上高仓。决口时这笔粮单独保全，急用再启封。", Action::Field(Task::StoreGrain)))
        } else if city.day >= 3 && desk.visited == 0 && !watch.busy(Lane::Magistrate) {
            Some(("opening-shelter", "去粥棚问清谁领不到粮", "走访一小时。问清安置和排队，再决定是否添急粥或分棚。", Action::Field(Task::VisitShelter)))
        } else if city.day >= 4 && accords.kept + accords.broken == 0
            && !watch.busy(Lane::Boat)
            && !accords.active.iter().any(Option::is_some) && accords.unavailable(city, 2).is_none() {
            Some(("opening-council", "渡船闲时，可以同钱掌柜议约", "粮行可先垫银 260 两，你要让渡船在限期前买回粮或秸料。先查库存和船期再签。", Action::Council(2)))
        } else { None };
        if let Some((key, title, detail, action)) = opening {
            alerts.push(crate::risk::Alert { key: key.into(), topic: "备办", title: title.into(), detail: detail.into(),
                action, due: watch.time + 48, urgent: false });
        }
    }
    if (city.flood > 0.0 || city.sheltered > 0.0) && watch.field_lack(Task::ServePorridge, city, desk).is_none() {
        alerts.push(crate::risk::Alert {
            key: "shelter-food".into(), topic: "赈棚", title: "走访已查出可以添急粥".into(),
            detail: "街巷有积水或高地已收容灾户。添急粥能让民心与棚户信任回升，并及时应上要求开粥的联呈。".into(),
            action: Action::Field(Task::ServePorridge), due: city.day * 24, urgent: false,
        });
    }
    crate::risk::sort_alerts(&mut alerts, watch);
    let river_pick = crate::risk::preventive_bank(city, &alerts);
    let mut rows = String::new();
    for a in &alerts {
        let (act, id, index, label, mark, reveal) = match a.action {
            Action::Order(id, place) => ("guide-order", id, place, crate::risk::order_name(id), format!("#place-{place}"), ""),
            Action::Bank(bank) => ("field-dike", "guide", bank, "看本堤工期", format!("#bank-{bank}"), ""),
            Action::Field(Task::SplitQueue) if desk.unavailable(Task::SplitQueue, city) == Some("先走访粥棚") =>
                ("guide-personal", "visit", 2, "去走访粥棚", "#place-2".into(), ""),
            Action::Field(Task::VisitShelter) => ("guide-personal", "visit", 2, "去走访粥棚", "#place-2".into(), ""),
            Action::Field(Task::CountGrain) => ("guide-personal", "count", 1, "去点主仓", "#place-1".into(), ""),
            Action::Field(task) => ("field-guide", task.action_id(), task.bank().unwrap_or(0), task.name(), format!("#place-{}", task.place()), ""),
            Action::Case(id, place) => ("county-open", "", id, "看原来报", format!("#place-{place}"), ""),
            Action::Council(side) => {
                let label = match a.key.as_str() {
                    "labor-repair" if side == 1 => "找王里正",
                    "ultimatum" if city.labor_petition().is_some() => "查看点役册",
                    _ => "听此方诉求",
                };
                ("council", "", side, label, "#council-launch".into(), "")
            }
            Action::Neighbor => ("neighbors", "", 0, "翻邻县簿", "#neighbors-launch".into(), ""),
            Action::Accounts => ("accounts-read", "book", 0, "核对钱粮账", "#accounts-launch".into(), ""),
            Action::Gate => ("scene", "", 0, "看南门备砖", "#place-0".into(), "#gate-prep-button"),
            Action::Mouth => ("scene", "", 0, "看堵口工序", "#place-0".into(), "#mouth-controls"),
            Action::River => ("scene", "", 0, "查看河防图", "#place-0".into(), "#river-compare"),
        };
        let level = if a.urgent { "urgent" } else if a.opportunity() { "opportunity" } else { "watch" };
        let level_label = match level { "urgent" => "紧急", "opportunity" => "可备办", _ => "留意" };
        let balanced = crate::risk::balanced(a, river_pick, watch);
        let limited = a.limited();
        let short = if matches!(a.topic, "县案" | "承诺" | "联呈" | "邻县" | "南门") {
            format!("余 {} 小时", a.due.saturating_sub(watch.time))
        } else if let Some(bank) = a.key.strip_prefix("bank-").and_then(|index| index.parse::<usize>().ok()) {
            let room = city.bank_clearance(bank) * 10.0;
            let margin = if room < 0.0 { format!("越顶 {:.1} 尺", -room) }
                else { format!("距堤顶 {room:.1} 尺") };
            match a.action {
                Action::Order(id, _) => format!("{margin} · {} {} 小时", crate::risk::order_name(id), watch::spec(id).hours),
                Action::Bank(_) => format!("{margin} · 加筑 {} 小时", watch::spec("dike").hours),
                _ => margin,
            }
        } else if matches!(a.key.as_str(), "grain" | "market" | "market-price" | "clinic") {
            let hours = a.due.saturating_sub(watch.time);
            if hours == 0 { "临到夜结".into() } else { format!("距预估结算 {hours} 小时") }
        } else if a.topic == "备办" || a.key == "shelter-food" {
            a.detail.split('。').next().unwrap_or_default().to_owned()
        } else { String::new() };
        let open_accounts = if matches!(a.action, Action::Accounts) { "data-accounts-open" } else { "" };
        let direct = matches!(a.action, Action::Case(_, _)) || a.opportunity();
        let heading = if let Some(node) = crate::mechanism_links::forecast_node(&a.key).filter(|_| !direct) {
            let context = crate::mechanism_links::context(node, &a.title, &a.detail, &crate::mechanism_links::time_label(a.due, true), "forecast");
            let bank = a.key.strip_prefix("bank-").map_or_else(String::new, |i| format!(r#"data-mechanism-bank="{i}""#));
            format!(r#"<button type="button" class="mechanism-report-link" aria-haspopup="dialog" data-mechanism-due="{}" data-mechanism-alert="{}" {bank} {context}>{} <span class="risk-link-caption">看原因与补救 ↗</span></button>"#,
                a.due, a.key, crate::mechanism_links::escape(&a.title))
        } else { crate::mechanism_links::escape(&a.title) };
        rows.push_str(&format!(
            r#"<li data-alert="{key}" data-topic="{topic}" data-level="{level}" data-mark="{mark}" data-reveal="{reveal}" data-short="{short}" data-balanced="{balanced}" data-limited="{limited}">
                <div class="risk-list-heading"><span class="risk-list-seal">{level_label}</span><strong>{heading}</strong></div><p>{detail}</p><button type="button" {open_accounts} data-act="{act}" data-id="{id}" data-i="{index}">{label}</button></li>"#,
            key = a.key, topic = a.topic, detail = a.detail,
        ));
    }
    if let Some(list) = el("campaign-risk-list") {
        if list.get_attribute("data-current").as_deref() != Some(&rows) {
            let _ = list.set_attribute("data-current", &rows);
            list.set_inner_html(&rows);
        }
    }
    show("campaign-risk-board", !alerts.is_empty());
}

fn render_river_command(city: &City, watch: &Watch, phase_plan: bool) {
    let peak = city.crest_outlook(watch.hour());
    let open_breach = city.breach > 0 && city.mouth < 3;
    let critical = if open_breach { city.breach_sec } else { city.critical_bank() };
    if let Some(board) = el("river-board") {
        let _ = board.set_attribute("data-breaches", &city.breach.to_string());
    }
    let goal = match city.breach {
        0 => "两次决口则提前失守".into(),
        1 => "已决口一次 · 再决即失守".into(),
        _ => format!("决口 {} 次", city.breach),
    };
    set_text("river-goal-status", &goal);
    let room = city.bank_clearance(critical);
    let crest_close = peak.as_ref().is_some_and(|surge| surge.days <= 3 && room <= surge.rise);
    let soaked = (0..SEC_NAMES.len()).filter(|&index| bank_status(city, index) == "soaked")
        .max_by(|&a, &b| city.sections[a].wet.total_cmp(&city.sections[b].wet));
    let unstable = (0..SEC_NAMES.len()).filter(|&index| bank_status(city, index) == "unstable")
        .max_by(|&a, &b| city.bank_breach_risk_today(a).total_cmp(&city.bank_breach_risk_today(b)));
    let (risk_bank, level, category, message) = match (bank_status(city, critical), unstable) {
        ("breach", _) => (critical, "urgent", "决口", "口门未合".to_owned()),
        ("over", _) => (critical, "urgent", "紧急堤情", clearance_label(room)),
        ("close", _) => (critical, if room == 0.0 { "urgent" } else { "watch" }, "水逼堤顶", clearance_label(room)),
        _ if crest_close => (critical, "watch", "汛峰压堤", "预计漫顶".to_owned()),
        (_, Some(index)) => (index, "watch", "堤身待验", "宜巡查".to_owned()),
        _ => soaked.map_or_else(|| (critical, "calm", "余量最小", clearance_label(room)),
            |index| (index, "watch", "浸透偏深", "宜巡验".to_owned())),
    };
    let bank_link = |bank, breach, category: &str, message: &str| {
        let node = if breach { "mouth" } else { "margin" };
        let title = format!("{} · {category}", SEC_NAMES[bank]);
        let note = format!("{message}。{}", city.bank_head_components(bank));
        let when = crate::mechanism_links::time_label(watch.time, false);
        let context = crate::mechanism_links::context(node, &title, &note, &when, "reading");
        format!(r#"data-mechanism-bank="{bank}" {context} aria-haspopup="dialog""#)
    };
    let name = SEC_NAMES[risk_bank];
    let bank_button = if level != "calm" {
        let link = bank_link(risk_bank, open_breach, category, &message);
        format!(r#"<button type="button" class="river-readout river-risk" data-level="{level}" {link}>
          <span>{category} <small class="risk-link-caption">看原因与补救 ↗</small></span><strong>{name}<small>{message}</small></strong></button>"#)
    } else {
        let disabled = if phase_plan { "" } else { "disabled" };
        format!(r#"<button type="button" class="river-readout river-risk" data-level="{level}" data-act="field-dike" data-id="guide" data-i="{risk_bank}" title="查看{name}拟批" {disabled}>
          <span>{category}</span><strong>{name}<small>{message}</small></strong></button>"#)
    };
    let outlook = peak.as_ref().map_or_else(|| "<p>暂无新的来水预报</p>".to_owned(), |surge| {
        let rise = match surge.days {
            0 => "今日起涨".to_owned(),
            1 => "明日起涨".to_owned(),
            n => format!("约{n}日后起涨"),
        };
        let timing = if surge.days == 0 && surge.sure {
            let pending = city.crests.iter().filter(|(at, _)| *at > watch.hour())
                .map(|(at, _)| format!("{at:02}:00")).collect::<Vec<_>>();
            if pending.is_empty() { String::new() } else { format!("<small>塘报待到 {}</small>", pending.join("、")) }
        } else if surge.days == 0 {
            "<small>购塘报可核来水时辰</small>".into()
        } else if surge.peak_in > surge.days {
            format!("<small>约{}日后见峰</small>", surge.peak_in)
        } else { String::new() };
        let precision = if surge.sure { "塘报" } else { "估计" };
        format!("<strong>{:.2}<small>丈</small></strong><p>{} · {rise} · {precision}</p>{timing}", surge.reach, surge.name)
    });
    set_html("river-command", &format!(
        r#"<div class="river-readout"><span>河道水位</span><button type="button" class="mechanism-metric" data-mechanism-open="water" aria-label="看河道水位的机制" aria-haspopup="dialog"><strong>{:.2}<small>丈</small></strong></button></div>
           <div class="river-readout" id="river-outlook"><span>下轮来水 · 预计峰顶</span>{outlook}</div>{bank_button}"#,
        city.water
    ));
    let scale = city.dike_cap().max(10.6);
    let position = |height: f64| (height / scale * 100.0).clamp(0.0, 99.8);
    let mut rows = String::from(r#"<div class="river-comparison-legend"><span>折算水势</span><span>堤顶</span><span>汛峰估计</span></div><div class="river-compare-grid">"#);
    for (index, name) in SEC_NAMES.iter().enumerate() {
        let section = &city.sections[index];
        let water = city.pressure(index);
        let flooded = open_breach && city.breach_sec == index;
        let status = bank_status(city, index);
        let label = if flooded { "口门未合".into() } else { clearance_label(section.dike - water) };
        let risk = city.bank_risk(index);
        let components = city.bank_head_components(index);
        let summary = if flooded { "已敞口".into() } else { format!("险度 {}", risk.label()) };
        let grade = match risk { BankRisk::Low => "low", BankRisk::Medium => "medium", BankRisk::High => "high", BankRisk::Open => "open" };
        let level = if flooded || water >= section.dike { "urgent" }
            else if risk != BankRisk::Low || section.dike - water <= 0.55 || peak.as_ref().is_some_and(|c| c.days <= 3 && water + c.rise >= section.dike) { "watch" }
            else { "" };
        let outlook = peak.as_ref().map_or(water, |c| water + c.rise);
        let marker = if peak.is_some() { "<i></i>" } else { "" };
        let focus = if !open_breach && index == critical { "<small class=\"bank-critical\">余量最小</small>" } else { "" };
        let (activation, caption) = if level.is_empty() {
            let disabled = if phase_plan { "" } else { "disabled" };
            (format!(r#"data-act="field-dike" data-id="guide" {disabled}"#), "")
        } else {
            let note = format!("{label}，{summary}");
            (bank_link(index, flooded, if flooded { "合龙" } else { "堤段险情" }, &note),
                r#"<small class="risk-link-caption">看原因与补救 ↗</small>"#)
        };
        rows.push_str(&format!(
            r#"<button type="button" {activation} data-i="{index}" data-risk="{status}" data-level="{level}" title="折算水势 {water:.2} 丈，堤顶 {dike:.2} 丈。{components}">
             <span class="bank-line"><span class="bank-name">{name}</span>{focus}<small class="bank-risk-grade" data-grade="{grade}">{summary}</small><strong class="bank-margin">{label}</strong></span>
             <span class="river-ruler" style="--water:{wetline:.2}%;--crest:{height:.2}%;--outlook:{forecast:.2}%" aria-hidden="true">{marker}</span>{caption}</button>"#,
            wetline = position(water), height = position(section.dike),
            forecast = position(outlook), dike = section.dike,
        ));
    }
    rows.push_str("</div>");
    set_html("river-compare", &rows);
}

pub fn forecasts_stop_waiting() -> bool {
    !REPLAY_RENDER.get() && web_sys::window().and_then(|window| window.document())
        .and_then(|doc| doc.document_element())
        .is_some_and(|html| matches!(html.get_attribute("data-campaign-hints").as_deref(), Some("frequent" | "balanced")))
}

pub fn render(
    city: &City, watch: &Watch, log: &[(u32, Msg)], phase_plan: bool, place: u8,
    draft: Option<Draft>, running: bool, accords: &Accords, council: Option<usize>,
    neighbors_open: bool, desk: &Desk,
) {
    render_watch(city, watch, phase_plan, draft.is_some() || council.is_some() || neighbors_open, running);
    disable("council-launch", !phase_plan);
    if let Some(launch) = el("council-launch") {
        let angry = city.angry();
        let overdue = accords.active.iter().flatten().any(|promise| promise.due <= city.day);
        let notice = if let Some(terms) = city.ultimatum_text() { terms }
            else if angry.value < 26.0 { format!("{}已不愿合作", angry.name) }
            else if overdue { "今日有约到期".into() } else { "查看各方约定".into() };
        let _ = launch.set_attribute("title", &notice);
        if let Some(terms) = city.labor_petition() {
            let _ = launch.set_attribute("data-i", &terms.a.to_string());
        } else {
            let _ = launch.remove_attribute("data-i");
        }
        let warn = city.polity.ultimatum.is_some() || angry.value < 26.0 || overdue;
        let _ = launch.set_attribute("data-concern", if warn { "true" } else { "false" });
    }
    let letters = city.neighbors.pending();
    let label = if letters > 0 { format!("邻县 {letters}") } else { "邻县".to_string() };
    set_text("neighbors-launch", &label);
    if let Some(launch) = el("neighbors-launch") {
        let tip = if letters > 0 {
            format!("{letters} 封邻县来信等着回覆。各函期限见邻县簿。")
        } else if city.neighbors.historical {
            "陈留、封丘、中牟的来函与会商。办结回文列本县朝誉和往来变化。".to_string()
        } else {
            "陈留、封丘、中牟的往来与关系；朝誉每十日随邻封评语一结".to_string()
        };
        let _ = launch.set_attribute("title", &tip);
        let _ = launch.set_attribute("data-concern", if letters > 0 { "true" } else { "false" });
    }
    // 顶栏
    set_text("day", &format!("第 {} 天", city.day.min(DAYS)));
    set_text("date", &crate::game::date_of(city.day.min(DAYS)));
    set_text("weather", city.rain_text());
    set_text("art-grain", &format!("{}石", fmt_n(city.grain)));
    set_text("art-silver", &format!("{}两", fmt_n(city.silver)));
    set_text("art-labor", &format!("{}人", fmt_n(city.labor)));
    set_text("art-bundles", &format!("{}垛", city.bundles));
    set_text("ap", &city.ap.to_string());
    set_text("moodv", &format!("{:.0}", city.morale));
    set_text("moodtag", if city.morale < 32.0 {
        "怨声起"
    } else if city.morale < 45.0 {
        "民力渐疲"
    } else if city.morale >= 60.0 {
        "尚可"
    } else {
        "平稳"
    });
    if let Some(e) = el("mood") {
        let cl = e.class_list();
        let _ = if city.morale < 32.0 { cl.add_1("low") } else { cl.remove_1("low") };
    }
    set_text("courtv", &format!("{:.0}", city.court.floor()));
    set_text("courttag", if city.court < 15.0 {
        "弹章将至"
    } else if city.court < 30.0 {
        "部文催办"
    } else if city.court < 45.0 {
        "奏疏难达"
    } else if city.day < city.relief_eligible_day() {
        "未到请赈期"
    } else if city.court >= 76.0 {
        "京中注目"
    } else if city.court >= 65.0 {
        "部议从优"
    } else if city.court >= 60.0 {
        "部议如常"
    } else {
        "赈项折减"
    });
    if let Some(e) = el("court") {
        let cl = e.class_list();
        let _ = if city.court < 45.0 { cl.add_1("low") } else { cl.remove_1("low") };
    }
    set_html("track", &format!("<i style=\"width:{}%\"></i>", (city.day as f64 / DAYS as f64 * 100.0).min(100.0)));

    // 汛情：水位与四段堤
    let margin = city.bank_clearance(city.critical_bank());
    if let Some(ui) = el("ui") {
        let cl = ui.class_list();
        let _ = if margin < 0.6 { cl.add_1("flood-close") } else { cl.remove_1("flood-close") };
    }
    set_html("gauge-detail", &bank_readings(city));
    set_html("rain-outlook", &forecast_html(city));
    render_river_command(city, watch, phase_plan);

    // 城中
    let mut s = String::new();
    let hardship = city.market_hardship(city.price, city.market_stock);
    let civic_price = city.civic_pressure.then(|| {
        if city.livelihood_balance && city.price > 0.70 {
            format!("米价过七钱 · 此项折税约 {:.0}%", hardship * 24.0)
        } else if hardship >= 0.04 { format!("民心承压 · 商税折减约 {:.0}%", hardship * 24.0) }
        else { "米价尚可负担".into() }
    });
    let price_note = if city.price >= 0.80 {
        "价高 · 民心日损"
    } else if city.price >= 0.68 {
        "价昂 · 民力渐紧"
    } else if city.price <= 0.45 {
        "谷贱 · 商贾不利"
    } else {
        "市面尚平"
    };
    s.push_str(&format!(
        "<div class=\"market\" title=\"开仓平粜能压价，籴粮则可能抬价。\"><div class=\"market-rate\"><span>米价</span><button type=\"button\" class=\"mechanism-metric\" data-mechanism-open=\"price\" aria-haspopup=\"dialog\" aria-label=\"看米价的机制\"><b>{:.2} <small>两／石</small></b></button></div>\
         <p><span>{}</span><span>平粜预计进银 {} 两</span></p></div>",
        city.price,
        civic_price.as_deref().unwrap_or(price_note),
        fmt_n(city.sell_gain())
    ));
    if city.midseason_relief {
        let empty = city.market_stock <= crate::game::MARKET_EMPTY_STOCK;
        let tight = city.market_stock <= crate::game::MARKET_WATCH_STOCK;
        let (level, state) = if empty { ("urgent", "有铺断粮") }
            else if tight { ("watch", "到粮转少") } else { ("", "粮铺有货") };
        let details = if city.market_shortage_nights > 0 { format!("已缺粮 {} 夜", city.market_shortage_nights) }
            else { format!("约可周转 {:.1} 日", city.market_stock) };
        s.push_str(&format!("<div class=\"livelihood-reading\" data-level=\"{level}\"><strong><button type=\"button\" class=\"mechanism-report-link\" data-mechanism-open=\"stock\" aria-haspopup=\"dialog\">市粮 · {state}</button></strong><span>{details}</span></div>"));
    }
    s.push_str("<div class=\"minor\"><div class=\"flabel\">民生与方略</div>");
    s.push_str(&stat("人口", &fmt_wan(city.pop), "口", "",
        "决口、疫病、饥荒都会减人。少于初时的三成半，城就空了。"));
    s.push_str(&format!(
        "<div class=\"stat\" data-stat=\"方略\" title=\"{}\"><span>方略</span><b>{}</b></div>",
        city.strategy_note(),
        city.strategy_name()
    ));
    if city.strategy != 0 {
        s.push_str(&format!("<p class=\"strategy-effect\">{}</p>", city.strategy_note()));
    }
    s.push_str(&format!(
        "<div class=\"flabel\">民情</div><div class=\"facs\">{}</div>",
        city.factions
            .iter()
            .enumerate()
            .map(|(index, f)| {
                let cls = if f.value < 26.0 {
                    "fac low"
                } else if f.value < 38.0 || city.civic_pressure && (index == 2 && f.value < 42.0 || index == 4 && f.value < 44.0) {
                    "fac warn"
                } else {
                    "fac"
                };
                let mut tags = String::new();
                if f.favor > 0 {
                    tags.push_str(&format!("<i class=\"fv\">情{}</i>", f.favor));
                }
                if f.grudge > 0 {
                    tags.push_str(&format!("<i class=\"gr\">怨{}</i>", f.grudge));
                }
                let (want, hold) = faction_agenda(index);
                format!(
                    "<button class=\"{}\" data-act=\"council\" data-i=\"{}\" title=\"所求：{}。所恃：{}。\">{}<b>{:.0}</b>{}</button>",
                    cls, index, want, hold, f.name, f.value, tags
                )
            })
            .collect::<String>()
    ));
    if let Some(terms) = city.labor_petition() {
        let text = city.ultimatum_text().unwrap_or_default();
        let progress = city.ultimatum_progress().unwrap_or_default();
        let disabled = if phase_plan { "" } else { "disabled" };
        s.push_str(&format!(r#"<div class="ultimatum"><b>劳役联呈</b><span>{text} {progress}</span>
            <button class="mechanism-report-link" data-act="council" data-i="{}" {disabled}>查看点役册</button></div>"#, terms.a));
    } else if let Some(text) = city.ultimatum_text() {
        s.push_str(&format!(
            "<div class=\"ultimatum\"><b>联手逼宫</b><span>{text} 期前向其中一方示好（输粟助漕、籴粮或发工钱），同盟会先散；被抛下的一方会记恨。</span></div>"
        ));
    }
    if city.day < city.polity.market_closed {
        s.push_str(&format!("<div class=\"ultimatum closed\"><b>粮行罢市</b><span>还有 {} 日。商税大减，米价上抬。</span></div>", city.polity.market_closed - city.day));
    }
    if city.day < city.polity.work_slow {
        s.push_str(&format!("<div class=\"ultimatum closed\"><b>河工抗役</b><span>还有 {} 日。加筑、浚河、开渠都出工不出力。</span></div>", city.polity.work_slow - city.day));
    }
    let (top, low, spread, loss, _) = city.projected_tilt();
    let conflict = city.power_pair().and_then(|(strong, weak, _)| {
        events::power_story(strong, weak).map(|event| format!("{}与{}可能因《{}》起争执。",
            city.factions[strong].name, city.factions[weak].name, event.title))
    });
    if loss > 0.0 || city.power_rank().2 >= 24.0 || conflict.is_some() {
        let headline = if loss > 0.0 {
            format!("{}与{}信任差约 {spread:.1} 点，今夜预计扣民心 {loss:.2} 点。", city.factions[top].name, city.factions[low].name)
        } else { "按眼下关系，今夜势倾项预计扣民心 0 点。".into() };
        s.push_str(&format!(r#"<div class="ultimatum closed"><b><button type="button" class="mechanism-report-link"
            data-mechanism-open="tilt" aria-haspopup="dialog">势倾</button></b><span>{headline}{}</span></div>"#,
            conflict.as_deref().unwrap_or("")));
    }
    if city.draft_count >= 2 && city.day.saturating_sub(city.last_conscript) <= 8 && city.polity.ultimatum.is_none() {
        s.push_str(&format!(r#"<div class="ultimatum"><b><button type="button" class="mechanism-report-link"
            data-mechanism-open="coalition" aria-haspopup="dialog">劳役联呈条件</button></b><span>{}</span></div>"#,
            crate::mechanism_links::escape(&city.conscription_outlook())));
    }
    let mut pending = String::new();
    for (side, promise) in accords.active.iter().enumerate() {
        if let Some(promise) = promise {
            pending.push_str(&format!(
                "<button type=\"button\" data-act=\"council\" data-i=\"{side}\">{}约 · 第{}日夜</button>",
                SIDES[side].name, promise.due
            ));
        }
    }
    if !pending.is_empty() { s.push_str(&format!("<div class=\"accord-pending\" aria-label=\"待销约定\">{pending}</div>")); }
    let health_threshold = city.plague_market_threshold();
    s.push_str(&stat("疫势", &format!("{:.1}", city.plague), "", if city.plague > 48.0 { "down" } else { "" },
        &format!("超过 48 有夜间病亡，超过 50 商税乘 0.85，超过 {health_threshold:.0} 每夜民心减 0.8、商贾信任减 0.4。")));
    if !city.plague_last.is_empty() {
        s.push_str(&format!(r#"<div class="livelihood-reading plague-reading"><button type="button" class="mechanism-report-link" data-mechanism-open="plague" aria-haspopup="dialog">昨夜疫势账</button><small>{}</small></div>"#,
            crate::mechanism_links::escape(&city.plague_last)));
    }
    if city.midseason_relief {
        let loss = city.clinic_crew_loss(city.clinic_waiting);
        let level = if city.clinic_waiting >= crate::game::CLINIC_OVERLOAD_COUNT || loss > 0.0 { "urgent" }
            else if city.clinic_waiting >= crate::game::CLINIC_WATCH_COUNT { "watch" } else { "" };
        let reasons = city.clinic_conditions(city.flood > 0.0, city.grain < city.daily_grain_need()).join("、");
        let staffing = if loss > 0.0 {
            format!("{}若留到夜结，明早点役少 {:.0} 人。", if reasons.is_empty() { "" } else { "。" }, loss)
        } else { String::new() };
        let backlog = city.clinic_waiting >= crate::game::CLINIC_WATCH_COUNT;
        let overload = if level == "urgent" { "data-overload=\"true\"" } else { "" };
        let note = format!("当前 {} 人待诊，昨夜新到 {} 人、接诊 {} 人。{}{}",
            city.clinic_waiting, city.clinic_new, city.clinic_seen, reasons, staffing);
        let context = crate::mechanism_links::context("clinic", "病坊候诊", &note,
            &crate::mechanism_links::time_label(watch.time, false), "reading");
        s.push_str(&format!("<div class=\"livelihood-reading clinic-reading\" data-level=\"{level}\"><strong><button type=\"button\" class=\"mechanism-report-link\" data-backlog=\"{backlog}\" {overload} {context} aria-haspopup=\"dialog\">病坊 · {} 人待诊</button></strong><span>昨夜新到 {} 人 · 接诊 {} 人</span><small>{reasons}{staffing}</small></div>",
            city.clinic_waiting, city.clinic_new, city.clinic_seen));
    }
    s.push_str(&thread_html(city));
    if city.river_decided {
        let (label, cls) = if city.inner_only {
            ("外郭已弃", "down")
        } else if city.river_shift > 0.5 {
            ("新河·城下", "down")
        } else {
            ("已挽归故道", "")
        };
        s.push_str(&stat("河道", label, "", cls, "河势已定。挽归故道与改行新河，之后的堤工与伤亡都不同。"));
    }
    if city.sheltered > 0.5 {
        s.push_str(&stat("首批上高阜", &fmt_n(city.sheltered), "人", "", "决口时人在高处，伤亡会少；但棚户挤在一处，疫气会添。"));
    }
    for (label, until, note) in [
        ("分棚缓增", if city.livelihood_watch || city.midseason_relief { city.shelter_queues_until() } else { 0 }, "分棚办结后缓解拥挤、湿冷或积水造成的新病例。"),
        ("赈粥供食", city.porridge_relief_ends(), if city.civic_pressure { "供食可减轻高价带来的民心和流民信任损失。" } else { "可查这几夜是否已经给棚户供食。" }),
    ] {
        let nights = until.saturating_sub(city.day);
        if nights > 0 { s.push_str(&stat(label, &format!("余 {nights} 夜"), "", "up", note)); }
    }
    if city.bless > 0 {
        s.push_str(&stat("祭典余荫", &format!("{}夜", city.bless), "", "up", "河工守夜更勤，隐患长得慢。"));
    }
    if city.dead > 0.5 {
        s.push_str(&stat("殁者", &fmt_n(city.dead), "人", "down", "已折损的人口。决口、疫病、饥荒各记一笔。"));
    } else {
        s.push_str(&stat("决口", &format!("{} 次", city.breach), "", if city.breach > 0 { "down" } else { "" }, "决口两次，这一局就提前收场。"));
    }
    s.push_str("</div>");
    set_html("stats", &s);

    if let Some(side) = council {
        render_council(city, watch, accords, side);
    } else if neighbors_open {
        render_neighbors(city, watch);
    } else {
        render_order_book(city, watch, desk, phase_plan, place, draft);
    }

    // 奏报
    let mut l = String::new();
    for (time, m) in log {
        let cls = match m.kind {
            Kind::Good => "good",
            Kind::Bad => "bad",
            Kind::Warn => "warn",
            Kind::Big => "big",
            Kind::Info => "",
        };
        let filed = (*time).min(DAYS * 24 - 1);
        let link = crate::mechanism_links::report_node(m).map_or_else(String::new, |(node, title)|
            crate::mechanism_links::report_link(node, title, &m.text, *time,
                m.posting.is_some_and(|p| p.is_night()) || !matches!(node, "crest" | "report" | "margin"), title));
        l.push_str(&format!(r#"<div class="li {cls}"><span class="d">{}日 {:02}时</span>{link}<span class="report-copy">{}</span></div>"#, filed / 24 + 1, filed % 24, m.text));
    }
    set_html("log", &l);
    if let Some(e) = el("log") {
        e.set_scroll_top(e.scroll_height());
    }
}

pub fn render_personal(desk: &Desk, city: &City, watch: &Watch, place: u8, visible: bool, pause_notice: Option<&str>) {
    show("personal-board", visible);
    if !visible { return; }
    let Some(note) = desk.notes.get(place as usize) else { return; };
    set_text("personal-place", ["堤上", "衙内", "市井"][place as usize]);
    let active = watch.active(Lane::Magistrate);
    let lead = match place {
        0 => "选一段看堤脚。若查出险情，可在该段拟批里挑「护住险脚」。",
        1 => "核清存粮和今夜口粮。核验后可在衙内差务里调粮入高仓。",
        _ => "问清谁还领不到粮、哪里排不开队，再在市井差务里拟批急粥或分队。",
    };
    let text = if let Some(job) = active {
        format!("你正在{}，预计 {} 办完。各班照常办差。", personal_job_label(job), due_clock(watch, job.due))
    } else if let Some((time, message)) = note {
        format!("{}日 {:02}:00 · {}", time / 24 + 1, time % 24, message)
    } else { lead.to_string() };
    set_text("personal-note", &text);

    let action = |task: Task, label: &str| {
        let lack = pause_notice.or_else(|| {
            if active.is_some() { Some("你正在亲办另一件事") } else { desk.unavailable(task, city) }
        });
        let detail = lack.unwrap_or("你亲办 · 1小时");
        format!(
            r#"<button type="button" class="personal-action" data-act="personal" data-id="{}" data-i="{}"{}><span>{}</span><small>{}</small></button>"#,
            task.action_id(), task.bank().unwrap_or(0),
            if lack.is_some() { " disabled" } else { "" },
            label, detail
        )
    };

    let mut actions = String::new();
    match place {
        0 => {
            for (i, bank) in SEC_NAMES.iter().enumerate() {
                actions.push_str(&action(Task::Survey(i), &format!("勘{}堤脚", bank)));
            }
        }
        1 => {
            actions.push_str(&action(Task::CountGrain, "清点仓粮"));
        }
        _ => {
            actions.push_str(&action(Task::VisitShelter, "走访粥棚"));
        }
    }
    set_html("personal-actions", &actions);
}

fn render_watch(city: &City, watch: &Watch, plan: bool, picking: bool, running: bool) {
    let hour = watch.hour();
    set_text("hour-label", &format!("{:02}:00", hour));
    set_text("hour-name", watch::bell(hour));
    set_text("auto-time", if running { "停候" } else { "行时" });
    for id in ["next-hour", "auto-time", "endday"] {
        if let Some(btn) = el(id) {
            if plan && !picking { let _ = btn.remove_attribute("disabled"); }
            else { let _ = btn.set_attribute("disabled", ""); }
        }
    }
    if let Some(btn) = el("auto-time") {
        let _ = btn.set_attribute("aria-pressed", if running { "true" } else { "false" });
    }
    if let Some(e) = el("day-hand") {
        let _ = e.set_attribute("style", &format!("--at:{}%", hour as f32 / 24.0 * 100.0));
    }
    set_text("roll-to", &format!("距子正 {}小时", 24 - hour));
    let gate_signal = if city.day == 12 && (8..gate::OPEN).contains(&hour) {
        watch.active(Lane::Boat).map_or("17时 · 南门候船".to_string(), |j| {
            let stop = watch.time - hour + gate::OPEN;
            if j.due <= stop { format!("17时南门候船 · {:02}时可回", j.due % 24) }
            else if j.due / 24 != watch.time / 24 { format!("赶不及南门 · 明日{:02}时回", j.due % 24) }
            else { format!("赶不及南门 · {:02}时回", j.due % 24) }
        })
    } else if city.south_gate_sealed { "南门曾封 · 高岸可接应".to_string() } else { String::new() };
    set_text("river-signal", &gate_signal);
    let mut jobs = String::new();
    for lane in watch::LANES {
        let active = watch.active(lane);
        let player = lane == Lane::Magistrate;
        let (text, left, pct, contrast) = match active {
            Some(j) if player => (
                format!("正在{}", personal_job_label(j)),
                format!("还要{}小时", j.due.saturating_sub(watch.time)),
                j.progress(watch.time) * 100.0,
                "working",
            ),
            Some(j) => (j.place().filter(|p| !j.name().contains(p)).map_or_else(||j.name().into(),|p|format!("{} · {}",p,j.name())), format!("还要{}小时", j.due.saturating_sub(watch.time)), j.progress(watch.time) * 100.0, "working"),
            None => ((if player { "未安排亲办" } else { "候命" }).into(), String::new(), 0.0, ""),
        };
        jobs.push_str(&format!(r#"<div class="work {} {}"><i style="width:{:.0}%"></i><small>{}</small><b>{}</b><span>{}</span></div>"#,
            lane.css(), contrast, pct, if player { "你" } else { lane.word() }, text, left));
    }
    set_html("work-lines", &jobs);
    show("mouth-controls",city.breach>0);
    if city.breach>0 {
        let steps = ["挂缆", "巡堤验漏", "填漏压实"];
        let mut steps_html = String::new();
        for (i, name) in steps.iter().enumerate() {
            let mark = if i < city.mouth as usize { " class=\"complete\"" }
                else if i == city.mouth as usize && city.river_decided { " aria-current=\"step\"" }
                else { "" };
            steps_html.push_str(&format!("<li{mark}>{name}</li>"));
        }
        set_html("mouth-steps", &steps_html);
        let phase=match city.mouth {0=>"敞口",1=>"已挂缆 · 尚有渗声",2=>"漏眼已记",_=>"压实完工"};
        let weather=if city.mouth_rough() && city.mouth<3 {" · 急溜，宜缓"}else{""};
        // 料价随米价走，按钮上就把这一步的银、料、夫役写明，免得点了才知道付不起。
        let quote = match city.mouth {
            0 => { let (b,s,l,_)=city.mouth_quote(); format!("此步银{:.0}两 · 料{}垛 · 夫役{:.0}",s,b,l) }
            1 => format!("验漏银{:.0}两 · 夫役10",city.order_silver("inspect")),
            2 => { let (b,s,l,_)=city.mouth_quote(); format!("此步银{:.0}两 · 料{}垛 · 夫役{:.0}",s,b,l) }
            _ => String::new(),
        };
        set_text("mouth-state",&format!("{} · {}{}｜秸料{}垛{}",SEC_NAMES[city.breach_sec],phase,weather,city.bundles,
            if quote.is_empty() { String::new() } else { format!("｜{}",quote) }));
        let label=match city.mouth {0=>"挂缆 · 8小时",1=>"巡堤验漏 · 2小时",2=>"填漏压实 · 4小时",_=>"口门已稳"};
        set_text("mouth-work",label);
        let lack = if city.mouth == 1 {
            ORDERS.iter().find(|order| order.id == "inspect").and_then(|order| order_lack(city, watch, order, None))
        } else { city.mouth_cost().err() };
        let job = watch.active(Lane::Dike);
        let advice = if city.mouth == 3 {
            "三道工序已办完。还可查最新回报里的用料和积水变化。".to_string()
        } else if !city.river_decided {
            "先在决口来报里定河势，再回这里看堵口工序。".to_string()
        } else if let Some(job) = job {
            format!("河工在办{}，{}。回报到了再发下一道。", job.name(), arrival(watch, job.due))
        } else if let Some(reason) = lack {
            format!("现在不能发这道差。{reason}。")
        } else if city.mouth_rough() && city.mouth != 1 {
            "眼下水贴堤肩，赶工可能把先前下的料冲走。看过水势再发令。".to_string()
        } else {
            match city.mouth {
                0 => "先挂缆拦料。发令后候河工回报，缆挂好才能验漏。",
                1 => "缆已经架好。发「巡堤验漏」，找出要填的漏眼。",
                _ => "漏眼已记，发「填漏压实」。回报确认压实后，这次堵口才算办完。",
            }.to_string()
        };
        set_text("mouth-guide", &advice);
        let (bundles, _, _, _) = city.mouth_quote();
        show("mouth-buy", city.river_decided && city.bundles < bundles && city.mouth < 3);
        disable("mouth-buy", !plan || picking);
        disable("mouth-work", !plan || picking || !city.river_decided || lack.is_some() || job.is_some());
    }
    if let Some(board) = el("river-board") {
        let _=board.set_attribute("data-flood",if city.flood>0.0 {"active"}else{"clear"});
        let _=board.set_attribute("data-camp",if city.evacuated || city.sheltered>0.0 {"lit"}else{"empty"});
        let affected_bank = if city.breach > 0 { city.breach_sec } else { city.critical_bank() };
        let _ = board.set_attribute("data-impact", &affected_bank.to_string());
        let dl = (city.water + 0.4 - city.dike).clamp(0.0, 0.80) / 0.80;
        let _ = board.set_attribute("data-light", if hour < 5 || hour > 18 { "night" } else { "day" });
        let p=watch.active(Lane::Boat).map_or(0.0,|j|j.progress(watch.time));
        let _=board.set_attribute("style",&format!("--crest:{:.2};--boat-on:{}",dl, if watch.busy(Lane::Boat){1}else{0}));
        if let Some(dot)=el("river-boat") {
            let x = 28.0 + 368.0 * p;
            let y = 87.0 + 28.0 * p - 85.0 * p * p;
            let _=dot.set_attribute("style",&format!("transform:translate({:.1}px,{:.1}px)",x,y));
        }
    }
    for (i, name) in SEC_NAMES.iter().enumerate() {
        let id = format!("bank-{}",i);
        if let Some(btn) = el(&id) {
            let working = watch.active(Lane::Dike).and_then(|job| job.target()) == Some(i);
            let (state, status, badge) = match bank_status(city, i) {
                "breach" => ("breach", "口门未合".into(), "决口"),
                "over" => ("warning", clearance_label(city.bank_clearance(i)), "漫"),
                _ if working => ("working", "施工中".into(), "工"),
                "close" => ("warning", clearance_label(city.bank_clearance(i)), "险"),
                "soaked" => ("warning", "浸透偏深".into(), "湿"),
                "unstable" => ("warning", "堤身待验".into(), "查"),
                _ => ("quiet", clearance_label(city.bank_clearance(i)), ""),
            };
            let _ = btn.set_attribute("data-state", state);
            let _ = btn.set_attribute("aria-label", &format!("查看{name}拟批，{status}"));
            set_text(&format!("bank-mark-{i}"), badge);
            if plan { let _=btn.remove_attribute("disabled"); }
            else { let _=btn.set_attribute("disabled",""); }
        }
    }
}

pub fn render_gate_prep(city: &City, watch: &Watch, ready: bool, plan: bool) {
    let hour = watch.hour();
    let show_prep = plan && city.day == 12 && hour < gate::OPEN;
    show("gate-prep", show_prep);
    if !show_prep { return; }
    let status = if ready { Some("砖已移到近埠，晚间船程缩至1小时") }
    else if watch.active(Lane::Dike).is_some_and(|job| matches!(job.work, Work::GatePrep)) {
        Some("河工正在搬砖")
    } else if hour + gate::PREP_HOURS > gate::OPEN { Some("来不及在黄昏前备砖") }
    else if watch.busy(Lane::Dike) { Some("河工正在别处") }
    else if city.ap == 0 { Some("今日差令已用完") }
    else { gate::shortfall(city, gate::PREP_COST) };
    set_text("gate-prep-state", status.unwrap_or("银75 · 夫8 · 一差 · 3小时，晚间船程省1小时"));
    disable("gate-prep-button", status.is_some());
}

fn disable(id: &str, disabled: bool) {
    if let Some(button) = el(id) {
        if disabled { let _ = button.set_attribute("disabled", ""); }
        else { let _ = button.remove_attribute("disabled"); }
    }
}

fn focus(id: &str) {
    use wasm_bindgen::JsCast;
    if let Some(node) = el(id).and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok()) {
        let _ = node.focus();
    }
}

pub fn show_gate(visible: bool) {
    show("gate-operation", visible);
    if let Some(base) = el("ui") {
        if visible { let _ = base.set_attribute("inert", ""); }
        else { let _ = base.remove_attribute("inert"); }
    }
    if visible { focus("gate-title"); }
}

pub fn render_gate(op: &Operation, city: &City, watch: &Watch, running: bool) {
    let hour = watch.hour();
    set_text("gate-clock", &format!("{hour:02}:00"));
    set_text("gate-water", if hour >= 21 { "来路断了" } else if hour >= 20 { "水漫石阶" } else { "水还在涨" });
    set_text("gate-door", op.door_note());
    set_text("gate-rescued", &format!("{}/18 人已到高地", op.saved));
    let pending = 18u32.saturating_sub(op.saved);
    set_text("gate-local-count", &if pending == 0 { "十八人已到北坡".into() }
        else if hour >= 21 { format!("{pending} 人仍困在埠头") }
        else { format!("{pending} 人候援") });
    set_text("gate-report", op.note);
    set_text("gate-resources", &format!("银 {:.0} 两 · 可调夫役 {:.0} 人", city.silver, city.labor));
    let (vessel, boat_route, position) = match watch.active(Lane::Boat) {
        Some(job) => {
            let eta = format!("{} · {:02}:00 到", job.name(), job.due % 24);
            let k = job.progress(watch.time);
            let quad = |start: f32, control: f32, end: f32| (1.0 - k).powi(2) * start + 2.0 * k * (1.0 - k) * control + k.powi(2) * end;
            match job.work {
                Work::Gate(Trip::Bricks) => (eta, "bricks", (quad(495.0,535.0,465.0), quad(310.0,247.0,211.0))),
                Work::Gate(_) => (eta, "rescue", (quad(495.0,349.0,226.0), quad(310.0,348.0,326.0))),
                _ => (eta, "away", (570.0, 355.0)),
            }
        }
        None => ("泊在近埠，可发船".to_string(), "idle", (495.0, 310.0)),
    };
    set_text("gate-vessel", &vessel);
    if let Some(map) = el("gate-operation") {
        let _ = map.set_attribute("data-route", boat_route);
        let _ = map.set_attribute("data-walk", if op.walking() { "active" } else { "idle" });
        let _ = map.set_attribute("data-level", if op.door_flooded { "flood" } else { "rising" });
        let _ = map.set_attribute("data-isolated", if op.saved < 18 && hour >= 21 { "yes" } else { "no" });
        let _ = map.set_attribute("data-door", if op.bricks { "closed" } else { "open" });
        let _ = map.set_attribute("data-rescue", if op.saved == 18 { "done" } else { "waiting" });
        let _ = map.set_attribute("data-arrival", if op.saved > 0 { "some" } else { "none" });
        let _ = map.set_attribute("data-dusk", if hour >= 21 { "night" } else if hour >= 20 { "late" } else { "early" });
    }
    if let Some(dot) = el("gate-boat") {
        let _ = dot.set_attribute("style", &format!("transform:translate({:.0}px,{:.0}px)", position.0, position.1));
    }
    for (i, order) in [
        format!("运砖 {}小时 · 银170 夫12", op.brick_hours()),
        "接人 3小时 · 银130 夫14".to_string(),
        "引路 2小时 · 夫8".to_string(),
    ].iter().enumerate() {
        let lack = op.lack(i, city, watch);
        let label = lack.unwrap_or(order.as_str());
        set_text(&format!("gate-place-note-{i}"), label);
        disable(&format!("gate-place-{i}"), op.finished || lack.is_some());
    }
    let instruction = if op.finished {
        "打开「看南门结报」，核对获救人数与门洞有没有及时堵住。".to_string()
    } else if let Some(job) = watch.active(Lane::Boat) {
        let extra = if op.lack(2, city, watch).is_none() {
            "可同时点北坡派人引路，再推进时辰。"
        } else { "点「过一小时」推进，等渡船靠岸再发下一趟。" };
        format!("{}已起程，{:02}:00 到。{extra}", job.name(), job.due % 24)
    } else if hour == gate::OPEN && !op.bricks {
        if op.brick_hours() == 1 {
            "砖已在近埠。可先运砖，18:00 卸完再派船接人，能赶在 21:00 断路时上岸。也可以先走北坡。".to_string()
        } else {
            "只有一条船。现在运砖，19:00 才能再出船，整趟接人就赶不及。选柳树埠先救人，或选南门先堵水；北坡可另派人同时引路。".to_string()
        }
    } else if op.lack(1, city, watch).is_none() {
        "渡船已靠岸。点柳树埠可接余下的人，发船后再推进时辰。".to_string()
    } else if op.lack(0, city, watch).is_none() {
        "渡船已靠岸。点南门可运砖。若水已经漫入，砖仍能挡住后续来水。".to_string()
    } else {
        "看各处地名下标的时限或缺额。推进时辰，等北坡和门洞回报。".to_string()
    };
    set_text("gate-help", &instruction);
    set_text("gate-flow", if running { "停下行时" } else { "连续行时" });
    if let Some(button) = el("gate-flow") {
        let _ = button.set_attribute("aria-pressed", if running { "true" } else { "false" });
    }
    show("gate-time-controls", !op.finished);
    set_text("gate-end", if op.trial { "回到标题" } else { "返回汛簿" });
    show("gate-end", op.finished);
    show("gate-folio", op.finished);
    if op.finished && !crate::county_ui::is_open() { focus("gate-folio"); }
}

fn stat(label: &str, value: &str, unit: &str, cls: &str, tip: &str) -> String {
    format!(
        "<div class=\"stat\" data-stat=\"{label}\" title=\"{tip}\"><span>{label}</span><b class=\"{cls}\">{value}<small>{unit}</small></b></div>"
    )
}

#[derive(Clone, Copy)]
pub enum Draft {
    Ordinary { order: &'static OrderDef, bank: Option<usize> },
    Field(Task),
}

struct DutyGroup {
    title: &'static str,
    primary: Lane,
    orders: &'static [&'static str],
}

fn duty_groups(place: u8) -> &'static [DutyGroup] {
    match place {
        0 => &[
            DutyGroup { title: "堤防 · 老杜", primary: Lane::Dike, orders: &["inspect", "dredge", "canal"] },
            DutyGroup { title: "河埠 · 许三娘", primary: Lane::Boat, orders: &["buyfascines", "relocate"] },
        ],
        1 => &[
            DutyGroup { title: "差房 · 文报与调役", primary: Lane::Office, orders: &["report", "relief", "conscript", "levy"] },
            DutyGroup { title: "漕运 · 交粮", primary: Lane::Boat, orders: &["tribute"] },
        ],
        _ => &[
            DutyGroup { title: "粮仓 · 开仓与采买", primary: Lane::Boat, orders: &["granary", "buygrain"] },
            DutyGroup { title: "街巷 · 赈济与善后", primary: Lane::Office, orders: &["porridge", "medicine", "bury", "sacrifice"] },
        ],
    }
}

pub fn order_at(place: u8, id: &str) -> Option<&'static OrderDef> {
    if !duty_groups(place).iter().any(|group| group.orders.contains(&id)) { return None; }
    ORDERS.iter().find(|order| order.id == id)
}

fn crew_status(watch: &Watch, lane: Lane) -> String {
    watch.active(lane).map_or_else(|| format!("{}候命", lane.word()), |job| {
        format!("{} · {}", job.name(), arrival(watch, job.due))
    })
}

fn personal_job_label(job: watch::Job) -> String {
    match job.work {
        Work::CountyCase(id, option) => story::find(id).and_then(|case| case.options.get(option))
            .map_or_else(|| job.name().into(), |order| order.label.into()),
        Work::Personal(Task::Survey(bank)) => format!("查看{}的堤脚", SEC_NAMES[bank]),
        _ => job.name().into(),
    }
}

fn due_clock(watch: &Watch, due: u32) -> String {
    let day = if due / 24 > watch.time / 24 { "明日 " } else { "" };
    format!("{}{:02}:00", day, due % 24)
}

fn arrival(watch: &Watch, due: u32) -> String {
    format!("{} 回报", due_clock(watch, due))
}

fn unanswered_river_report<'a>(watch: &Watch, desk: &Desk, receipts: &'a [crate::folio::Receipt]) -> Option<&'a crate::folio::Receipt> {
    receipts.iter().rev().find(|receipt| receipt.title == "堤下异响").filter(|receipt| {
        watch.time.saturating_sub(receipt.time) < 24 && desk.last_patrol.is_none_or(|time| time <= receipt.time)
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeskIntro {
    Legacy,
    Handoff,
    River,
    Supplies,
    Market,
    Full,
}

impl DeskIntro {
    fn panel(self) -> Option<&'static str> {
        match self {
            Self::Handoff => Some("handoff"),
            Self::River => Some("river"),
            Self::Supplies => Some("supplies"),
            Self::Market => Some("market"),
            Self::Legacy | Self::Full => None,
        }
    }

    pub fn next(self) -> Option<(&'static str, Self)> {
        match self {
            Self::Handoff => Some(("river", Self::River)),
            Self::River => Some(("supplies", Self::Supplies)),
            Self::Supplies => Some(("market", Self::Market)),
            Self::Market => Some(("neighbors", Self::Full)),
            Self::Legacy | Self::Full => None,
        }
    }
}

pub fn desk_intro_layout(step: DeskIntro) {
    let Some(root) = el("ui") else { return; };
    let previous = root.get_attribute("data-desk-intro");
    let next = step.panel();
    if previous.as_deref() == next { return; }
    match next {
        Some(panel) => { let _ = root.set_attribute("data-desk-intro", panel); }
        None => { let _ = root.remove_attribute("data-desk-intro"); }
    }
    if let Some(chart) = el("river-chart") {
        if step == DeskIntro::River {
            let _ = chart.set_attribute("open", "");
        } else if previous.as_deref() == Some("river") {
            let _ = chart.remove_attribute("open");
        }
    }
    if let Some(ledger) = el("city-ledger") {
        if step == DeskIntro::Market {
            let _ = ledger.set_attribute("open", "");
        } else if previous.as_deref() == Some("market") {
            let _ = ledger.remove_attribute("open");
        }
    }
    for panel in ["ui", "stage", "right"] {
        if let Some(node) = el(panel) { node.set_scroll_top(0); }
    }
}

pub fn desk_intro_note(step: DeskIntro) -> bool {
    let Some((action, _)) = step.next() else { return false; };
    let (speaker, title, line, label) = match step {
        DeskIntro::Handoff => ("老杜 · 堤上", "四段堤各有水线",
            "东堤这两根桩只管这一处。大人请看图，哪段的水快贴到堤顶，今夜就多留一班人。", "摊开河防图"),
        DeskIntro::River => ("老杜 · 堤上", "先看水离堤顶几尺",
            "先对照四段水线。余量最少的段有金签，点它可拟批。夜里听见闷响、堤脚渗水带沙，也值得巡验。", "去衙内看钱粮"),
        DeskIntro::Supplies => ("仓吏 · 签押房", "工料要从库里支",
            "钱粮栏写着主仓还够吃几日。每件差事要多少银、哪班人去、几时回，拟批上都写着。", "去市井看城中明细"),
        DeskIntro::Market => ("赵五 · 市井", "有粮还得领得到",
            "城南还有人买不到米。先看城中明细的米价，再到五方议事听各家缺什么。差房那本邻县簿，还记着能往哪儿借船。", "翻开邻县簿"),
        DeskIntro::Legacy | DeskIntro::Full => return false,
    };
    set_html("field-guide", &format!(
        "<span class=\"desk-intro-speaker\">{speaker}</span><h3>{title}</h3><p>{line}</p>\
         <button type=\"button\" class=\"arrival-next\" data-act=\"desk-unfold\" data-id=\"{action}\">{label}</button>\
         <button type=\"button\" class=\"arrival-skip\" data-act=\"desk-unfold\" data-id=\"full\">展开全部面板</button>"
    ));
    show("field-guide", true);
    true
}

pub fn arrival_guide(watch: &Watch, story: &Story, visible: bool, field_first: bool) -> bool {
    let step = if visible { story::find(1).map(|case| story.state(case)) } else { None };
    let contents = match step {
        Some(Status::Open { .. }) => Some(("report", "老杜在东堤等你",
            if field_first { "新接县印，东堤昨夜就伤了两根桩。先听老杜怎么说，看船还能不能照旧靠岸。" }
            else { "方略已定。先去看断桩，弄清船还能不能照旧靠岸。" }.into(),
            "county-open", "", 1, "接东堤来报")),
        Some(Status::Working(_)) => watch.jobs.iter()
            .find(|job| matches!(job.work, Work::CountyCase(1, _)))
            .map(|job| if job.lane == Lane::Magistrate {
                ("wait", "你正在东堤",
                    format!("{}，预计 {} 办完。下方时牌会显示你的进度。", personal_job_label(*job), due_clock(watch, job.due)),
                    "end", "", 0, "完成勘验")
            } else {
                ("wait", "东堤已交办",
                    format!("{}已领差，预计{}。下方时牌会显示进度。", job.lane.word(), arrival(watch, job.due)),
                    "end", "", 0, "等东堤回报")
            }),
        Some(Status::Done(_)) => Some(("receipt", "东堤回报到了",
            "先查这件差的回执，看看人去了哪里、事办到哪一步。".into(),
            "county-book", "first-case", 0, "看这件差的结果")),
        _ => None,
    };
    if let Some(ui) = el("ui") {
        if let Some((state, ..)) = contents.as_ref() {
            let _ = ui.set_attribute("data-arrival", state);
        } else {
            let _ = ui.remove_attribute("data-arrival");
        }
    }
    let Some((_, title, note, act, id, index, label)) = contents else { return false; };
    set_html("field-guide", &format!(
        "<h3>{title}</h3><p>{note}</p>\
         <button type=\"button\" class=\"arrival-next\" data-act=\"{act}\" data-id=\"{id}\" data-i=\"{index}\">{label}</button>\
         <button type=\"button\" class=\"arrival-skip\" data-act=\"arrival-skip\">自由办理</button>"
    ));
    show("field-guide", true);
    true
}

pub fn strategy_prompt() {
    set_html("field-guide", "<h3>师爷把三张单子摊开</h3><p>查过堤，也看过库银了。接下来可议该先安置、分水还是护堤。手上有急差，也可以照常去办。</p>\
        <button type=\"button\" data-act=\"strategy-open\">比较三种做法</button>");
    show("field-guide", true);
}


fn order_lack(city: &City, watch: &Watch, order: &OrderDef, bank: Option<usize>) -> Option<&'static str> {
    if watch.busy(watch::spec(order.id).lane) { return Some("已领别差"); }
    if city.ap == 0 { return Some("今日差令已用完"); }
    if bank.is_some_and(|i| city.sections[i].dike >= city.dike_cap() - 0.01) { return Some("此段堤已高极"); }
    city.can_order(order.id).err()
}

fn labor_petition_sheet(city: &City, watch: &Watch, terms: crate::game::Ultimatum) -> String {
    use crate::game::{FIELD_LEAVE_CREW, LABOR_PETITION_MIN_CREW, LABOR_PETITION_TRUST, LaborReply};
    let after = city.labor - FIELD_LEAVE_CREW;
    let options = if let Some(reply) = city.polity.labor_reply {
        let status = match reply {
            LaborReply::ReturnToFields => "已回批 · 放一班回田",
            LaborReply::KeepCrews => "已回批 · 保留原堤班",
        };
        format!(r#"<p class="labor-reply-seal">{status}</p>"#)
    } else {
        let disabled = if after < 0.0 { "disabled" } else { "" };
        let after_note = if after < 0.0 { "眼下可调人手不足十二人。".to_owned() }
            else if after < LABOR_PETITION_MIN_CREW {
                format!("当前余 {after:.0} 人，低于到期所需的 {LABOR_PETITION_MIN_CREW:.0} 人。")
            } else { format!("当前余 {after:.0} 人。") };
        format!(r#"<div class="labor-petition-options">
            <button type="button" data-act="labor-reply" data-i="0" {disabled}><strong>放一班回田</strong>
                <span>至第 {due} 日夜结前，可调夫役少 {FIELD_LEAVE_CREW:.0} 人。农户信任 +{LABOR_PETITION_TRUST:.0}。{after_note}</span></button>
            <button type="button" data-act="labor-reply" data-i="1"><strong>保留原堤班</strong>
                <span>眼下仍有 {crew:.0} 人可调。村里缺人耕作，农户信任 −{LABOR_PETITION_TRUST:.0}。</span></button>
            </div>"#, due=terms.due, crew=city.labor)
    };
    let progress = city.ultimatum_progress().unwrap_or_default();
    let advice = crate::risk::politics::petition(city, watch);
    let forecast = advice.as_ref().map_or("", |plan| plan.summary.as_str());
    let shortage = city.labor < LABOR_PETITION_MIN_CREW
        + if city.polity.labor_reply.is_none() { FIELD_LEAVE_CREW } else { 0.0 };
    let favor = if shortage && city.favor_of("农户") > 0 {
        r#"<button type="button" class="labor-borrow" data-act="favor" data-id="农户">请王里正通融，增调 35 人</button>
           <p class="labor-petition-terms">用一份农户人情，当场补人，农户信任 −3。停征日数照旧。</p>"#
    } else { "" };
    format!(r#"<section class="labor-petition" aria-labelledby="labor-petition-title">
        <header><h3 id="labor-petition-title"><button type="button" data-gloss-term="点役册" aria-haspopup="dialog">点役册</button></h3>
        <span>第 {due} 日夜结前回批</span></header>
        <p><b>王里正</b>「再不放人回田，几家就赶不上下种了。」</p>
        <p><b>老杜</b>「能放一班，但临水时，手里得留二十六个人能调。」</p>
        <p class="labor-petition-progress">{progress}</p>
        <p class="labor-petition-terms">{forecast}</p>
        {favor}
        {options}
        <p class="labor-petition-terms">到期查回批、停征三日和留班人数。失期后两日，加筑、浚河与开渠的成效会打折。</p>
        </section>"#, due=terms.due)
}

fn render_council(city: &City, watch: &Watch, accords: &Accords, side: usize) {
    let opening = el("orders").is_some_and(|orders|
        orders.query_selector(".accord-tabs").ok().flatten().is_none());
    let group = &SIDES[side];
    let portrait = crate::cast::bust(crate::cast::find(group.speaker));
    let promise = accords.proposed(city, side);
    let active = accords.active[side].is_some();
    let trust = city.fac(group.name);
    let reason = accords.unavailable(city, side);
    let state = if active { "待销约" } else if trust >= 60.0 { "愿意相助" }
        else if trust >= 34.0 { "愿意商议" } else { "暂不合作" };
    let tabs = SIDES.iter().enumerate().map(|(i, other)| {
        let allied = city.polity.ultimatum.is_some_and(|u| u.a == i || u.b == i);
        let waiting = if allied { "<i>盟</i>" } else if accords.active[i].is_some() { "<i>约</i>" } else { "" };
        format!("<button type=\"button\" data-act=\"council\" data-i=\"{i}\" aria-pressed=\"{}\">{}{waiting}</button>", i == side, other.name)
    }).collect::<String>();
    let sign = if active { String::new() } else {
        format!("<button type=\"button\" class=\"seal-order\" data-act=\"accord-sign\"{}>立约</button>",
            if reason.is_some() { " disabled" } else { "" })
    };
    let walkthrough = if active {
        let (act, id, index, label) = match side {
            0 => ("guide-order", "granary", 2, "查看平粜拟批"),
            1 => ("guide-order", "inspect", 0, "查看巡堤拟批"),
            2 => ("guide-order", "buygrain", 2, "查看购粮拟批"),
            3 => ("guide-order", "porridge", 2, "查看煮赈拟批"),
            _ => ("field-dike", "guide", promise.bank, "查看指定堤段"),
        };
        format!("<div class=\"guide-inset\"><p>把约定办到回报。发出差令后，仍要给接差的人留够时间。</p>\
            <button type=\"button\" data-act=\"{act}\" data-id=\"{id}\" data-i=\"{index}\">{label}</button></div>")
    } else if accords.kept == 0 && accords.broken == 0 {
        "<p class=\"guide-inset\">先比「愿出」「县里」「期限」。点立约会收下垫付，然后还须派人取到回报。</p>".into()
    } else { String::new() };
    let favor = city.favor_of(group.name);
    let use_favor = if favor > 0 {
        format!("<button type=\"button\" class=\"accord-favor\" data-act=\"favor\" data-id=\"{}\">请此方通融 · 余 {favor} 次</button>", group.name)
    } else { String::new() };
    let favor_offer = if favor > 0 {
        let exchange = ["借粮 1,200 石，十日后可能来追问借粮", "增调夫役 35 人", "借银 450 两，十日后可能来议还款",
            "问到三日水情", "帮最薄的堤段压护，其余堤也获排水"][side];
        format!("<p class=\"guide-inset\">一次通融可{exchange}。每次消耗一点人情，并减此方信任 3 点。</p>")
    } else { String::new() };
    let last_result = accords.last_result[side].map_or_else(String::new, |(day, kept)| {
        let outcome = if kept { "差事已经回报，销约。信任 +6，记下一份人情（最多三份）。" }
            else { "到期未收到回报，失约。信任 −12，增加一笔旧怨。" };
        format!("<p class=\"guide-inset\">上一次约定 · 第 {day} 日。{outcome}</p>")
    });
    let grudge = city.grudge_of(group.name);
    let grudge_note = if grudge > 0 {
        let consequence = ["粮行延迟开门，价格抬高", "各村临时留人，少 4 名夫役", "船户追讨最多 35 两脚钱", "棚户怨言拖累民心", "河工缩班，薄弱堤段浸透加深"][side];
        format!("<p class=\"dispatch-warning\">旧怨 {grudge}。夜结可能出现{consequence}。</p>")
    } else { String::new() };
    let note = reason.filter(|_| !active).map_or_else(String::new, |why| format!("<p class=\"dispatch-warning\">{why}</p>"));
    let cargo_note = if city.civic_pressure && side == 2 {
        "<p class=\"guide-inset\">约内办成购粮，官米照常入主仓，粮行另搭船添铺面周转粮，压低市价。只买秸料也能销约，粮铺没有这趟补粮。</p>"
    } else { "" };
    let (want, hold) = faction_agenda(side);
    let effect = faction_effect(city, side);
    let labor_sheet = city.labor_petition().filter(|u| u.a == side || u.b == side)
        .map(|u| labor_petition_sheet(city, watch, u)).unwrap_or_default();
    let allied = city.polity.ultimatum.filter(|u| labor_sheet.is_empty() && (u.a == side || u.b == side))
        .and_then(|_| city.ultimatum_text())
        .map(|terms| format!("<div class=\"dispatch-warning\"><strong>两方联呈</strong><p>{terms}</p><p>{}</p></div>",
            city.ultimatum_progress().unwrap_or_default())).unwrap_or_default();
    show("order-book", true);
    set_text("order-room", "五方议事");
    set_text("ord-sub", state);
    set_html("orders", &format!(
        "<div class=\"accord-tabs\" role=\"group\" aria-label=\"议事对象\">{tabs}</div>{labor_sheet}\
         <section class=\"accord-sheet\" aria-label=\"{}的约定\">\
         <div class=\"accord-person\">{portrait}<div><h3>{}</h3><span>信任 {:.0}</span></div></div>\
         <p class=\"accord-voice\">{}</p>\
         <dl><div><dt>所求</dt><dd>{}</dd></div><div><dt>所恃</dt><dd>{}</dd></div>\
         <div><dt>此时</dt><dd>{}</dd></div>\
         <div><dt>{}</dt><dd>{}</dd></div><div><dt>县里</dt><dd>{}</dd></div>\
         <div><dt>期限</dt><dd>第 {} 日夜前办完</dd></div></dl>{allied}{note}{cargo_note}{walkthrough}{last_result}{grudge_note}{favor_offer}\
         <div class=\"dispatch-actions\">{use_favor}<button type=\"button\" data-act=\"council-close\">返回差务</button>{sign}</div></section>",
        group.name, group.speaker, trust, group.ask, want, hold, effect,
        if active { "已交" } else { "愿出" }, group.advance,
        Accords::target(side, promise), promise.due
    ));
    if opening {
        if let Some(anchor) = el("orders").and_then(|node| node.query_selector(".accord-tabs").ok().flatten()) {
            anchor.scroll_into_view();
        }
    }
}

/// 邻县簿：三家各自的来信、关系与上次往来；回信即动朝誉。
fn render_neighbors(city: &City, watch: &Watch) {
    show("order-book", true);
    set_text("order-room", "邻县簿");
    let pending = city.neighbors.pending();
    let sub = if pending > 0 { format!("{pending} 封待覆") } else { "暂无来信".to_string() };
    set_text("ord-sub", &sub);
    if city.neighbors.historical {
        render_river_neighbors(city, watch);
        return;
    }
    let mut html = format!(
        "<p class=\"dispatch-context\">朝誉 {:.0} · 三县均值 {:.0} · 第 {} 日抚台下考，按当下来往预计 {:+.1}。请赈须朝誉至少 45，且要等到第 {} 日。朝誉低于 15 有罢官之虞。</p>",
        city.court.floor(), city.neighbors.avg(), city.neighbors.exam_day, city.neighbors.projected(), city.relief_eligible_day()
    );
    for (i, n) in city.neighbors.list.iter().enumerate() {
        let word = neighbors::Neighbors::word(n.relation);
        let mut body = String::new();
        match n.ask {
            Some(ask) => {
                let complaint = ask.kind == neighbors::AskKind::Complaint;
                let (message, actions): (&str, &[(&str, &str, Option<&str>)]) = if complaint {
                    (neighbors::complain_text(i), &[
                        ("nb-argue", "申辩", neighbors::lack(city, watch, i, false)), ("nb-admit", "认了", None)
                    ])
                } else {
                    (neighbors::ask_text(ask.kind), &[
                        ("nb-full", "全应", neighbors::lack(city, watch, i, false)),
                        ("nb-half", "半应", neighbors::lack(city, watch, i, true)),
                        ("nb-refuse", "辞", None),
                    ])
                };
                let controls = actions.iter().map(|(action, label, lack)| {
                    let comment = lack.map_or(String::new(), |why| format!(" disabled title=\"{why}\""));
                    let half = *action == "nb-half";
                    let duration = if complaint || *action == "nb-refuse" { String::new() } else {
                        neighbors::Aid::new(city, i, ask.kind, half).work()
                            .map_or(String::new(), |(_, hours, _)| format!(" · {hours}小时"))
                    };
                    let detail = lack.map_or(String::new(), |why| format!(" · {why}"));
                    format!("<button type=\"button\" data-act=\"{action}\" data-i=\"{i}\"{comment}>{label}{duration}{detail}</button>")
                }).collect::<String>();
                let full = neighbors::full_text(ask.kind);
                let half = neighbors::half_text(ask.kind).map_or(String::new(), |text| format!("<p class=\"nb-cost\">{text}</p>"));
                let hours = ask.due.saturating_sub(1).saturating_mul(24).saturating_sub(watch.time);
                let stamp = crate::folio::neighbor_severity(ask.kind, hours).stamp();
                body.push_str(&format!(
                    "<p class=\"nb-due case-heading-meta\">{stamp}<span>限第 {} 日夜前回覆</span></p>{}<p class=\"nb-ask\">{message}</p><p class=\"nb-cost\">{full}</p>{half}\
                     <div class=\"nb-actions\">{controls}</div>",
                    ask.due.saturating_sub(1), crate::folio::picture(crate::folio::neighbor(ask.kind)),
                ));
                if n.times == 1 {
                    let instruction = if complaint { "先看申辩的花费，再决定申辩或承认。过期会按承认处理。" }
                        else { "先比全应、半应需要的人手和资源。若答应的是差事，还要等实际办完；逾期未回视作辞谢。" };
                    body.insert_str(0, &format!("<p class=\"guide-inset\">{instruction}</p>"));
                }
            }
            None => body.push_str(&format!("<p class=\"nb-quiet\">眼下无信。上次：{}</p>", n.last)),
        }
        if let Some(promise) = n.promise {
            body.push_str(&format!("<p class=\"nb-due\">第 {} 日待收 · {}</p>", promise.due, neighbors::gift_label(promise.gift)));
        }
        html.push_str(&format!(
            "<section class=\"nb-card{}\"><header><b>{}</b><span>{}</span><em>关系 {:.0} · {}</em></header>\
             <p class=\"nb-officer\">{}</p>{}</section>",
            if n.ask.is_some() { " hot" } else { "" },
            n.name, n.seat, n.relation, word, n.officer, body
        ));
    }
    html.push_str("<div class=\"dispatch-actions\"><button type=\"button\" data-act=\"nb-close\">返回差务</button></div>");
    set_html("orders", &html);
}

fn render_river_neighbors(city: &City, watch: &Watch) {
    use std::fmt::Write;
    use crate::neighbor_cases;
    let mut html = format!(
        r#"<div class="nb-river-intro"><p>看哪条路断、哪一班人腾得出。办完来函逐件记朝誉；应下的差事办结后，对方仍会按本县水情再来续函，续函另计限期。</p>
        <button type="button" data-atlas-open="neighbors" aria-haspopup="dialog">看三县方位</button>
        <span>朝誉 {:.0}</span></div>"#, city.court);
    let mut order = [0, 1, 2];
    order.sort_by_key(|&i| city.neighbors.list[i].ask.map_or(u32::MAX, |ask| ask.due));
    for i in order {
        let n = &city.neighbors.list[i];
        let _ = write!(html, "<section class=\"nb-card{}\"><header><b>{}</b><span>{}</span><em>关系 {:.0}</em></header>",
            if n.ask.is_some() { " hot" } else { "" }, n.name, n.seat, n.relation);
        if let Some((ask, case)) = n.ask.and_then(|ask| neighbor_cases::get(ask.kind).map(|case| (ask, case))) {
            let hours = ask.due.saturating_sub(1).saturating_mul(24).saturating_sub(watch.time);
            let stamp = crate::folio::neighbor_severity(ask.kind, hours).stamp();
            let thread = crate::story::threads::neighbor(ask.kind).name();
            let _ = write!(html,
                r#"<h3 class="nb-case-title case-heading-meta">{stamp}<span>{}</span></h3><p class="nb-due">{thread} · 第 {} 日夜前回覆</p>
                <p class="nb-ask">{}</p><p class="nb-cost">{}</p>
                <button type="button" class="nb-atlas" data-atlas-open="{}">看地点与河路</button>
                <div class="nb-river-actions">"#,
                case.title, ask.due.saturating_sub(1), case.notice, case.description, case.atlas);
            for (ix, choice) in case.choices.iter().enumerate() {
                let lack = neighbors::lack(city, watch, i, ix == 1);
                let aid = neighbors::Aid::new(city, i, ask.kind, ix == 1);
                let hours = aid.work().map_or(choice.hours, |(_, hours, _)| hours);
                let mut costs = format!("{} · {}小时", choice.lane.word(), hours);
                if aid.known_route { costs.push_str(" · 沿上次会测路线，少走2小时"); }
                for (label, amount, unit) in [
                    ("银", choice.silver, "两"), ("粮", choice.grain, "石"),
                    ("夫", u16::from(choice.crew), "人"), ("秸料", u16::from(choice.bundles), "垛"),
                ] {
                    if amount > 0 { let _ = write!(costs, " · {label}{amount}{unit}"); }
                }
                let reason = lack.map_or_else(String::new, |why| {
                    watch.active(choice.lane).map_or_else(|| why.to_string(), |job|
                        format!("{why}，{}", arrival(watch, job.due)))
                });
                let _ = write!(html,
                    r#"<button type="button" data-act="{}" data-i="{i}"{}>
                    <strong>{}</strong><small>{costs}</small><span>{}</span>{}</button>"#,
                    if ix == 0 { "nb-full" } else { "nb-half" },
                    if lack.is_some() { " disabled" } else { "" },
                    choice.label, format_args!("{} · 两县往来 +{}", choice.effect, if ix == 0 { 7 } else { 3 }),
                    if reason.is_empty() { String::new() } else { format!("<em>{reason}</em>") });
            }
            let _ = write!(html,
                r#"<button type="button" data-act="nb-refuse" data-i="{i}">复函说明本县难以抽调<small>不用本县人和料，对方另求援。两县往来 −2。</small></button></div>
                <details class="nb-evidence"><summary>史料与改编</summary>
                <p>链接可查水路、应对与机构。工期、人数、代价与两县会签细节为游戏设定。</p>"#);
            for id in case.evidence {
                let _ = write!(html, "<button type=\"button\" class=\"nb-atlas\" data-archive=\"{id}\">查看 {id}</button>");
            }
            html.push_str("</details>");
        } else {
            let _ = write!(html, "<p class=\"nb-quiet\">{}</p>", n.last);
            if n.times == 0 {
                let concern = ["汛峰将至，互报水位。东段进水后，另议接应。", "北岸看汛势、险脚和夜班能不能接上。", "西路先看筏口通不通，城中有积水再议会工。"];
                let _ = write!(html, "<p class=\"nb-cost\">{}</p>", concern[i]);
            }
            if neighbor_cases::followup_owed(city, i) {
                html.push_str("<p class=\"nb-cost\">上回全应了封丘会防。北堤若转浸透，或临近汛峰，封丘可能再来函请夜班口粮。</p>");
            }
            if let Some(job) = watch.jobs.iter().find(|job| matches!(job.work, Work::NeighborAid(aid) if aid.county == i)) {
                let _ = write!(html, "<p class=\"nb-due\">{} · {}</p>", job.name(), arrival(watch, job.due));
            }
            if neighbors::requestable(city, i) {
                let label = if i == 0 { "主动联络陈留报汛" } else { "主动邀中牟会工" };
                let _ = write!(html, "<button type=\"button\" class=\"nb-atlas\" data-act=\"nb-init\" data-i=\"{i}\">{label}</button>");
            }
        }
        html.push_str("</section>");
    }
    html.push_str("<div class=\"dispatch-actions\"><button type=\"button\" data-act=\"nb-close\">返回差务</button></div>");
    set_html("orders", &html);
}

fn render_order_book(city: &City, watch: &Watch, desk: &Desk, plan: bool, place: u8, draft: Option<Draft>) {
    show("order-book", plan);
    if !plan { return; }
    let (place_name, mut html) = match place {
        0 => ("堤上差务", "<p class=\"dispatch-context\">点河图或堤况里的堤段，查看拟批。</p>".into()),
        1 => ("衙内差务", String::new()),
        _ => ("市井差务", format!("<p class=\"dispatch-context\">全城今夜约需 {} 石口粮。</p>", fmt_n(city.daily_grain_need()))),
    };
    let previous_title = el("order-draft-title").and_then(|title| title.text_content());
    set_text("order-room", place_name);
    set_text("ord-sub", if draft.is_some() { "待落签" } else { "" });
    if let Some(draft) = draft {
        let html = match draft {
            Draft::Ordinary { order, bank } => draft_html(city, watch, desk, order, bank),
            Draft::Field(task) => field_draft(city, watch, desk, task),
        };
        set_html("orders", &html);
        if previous_title != el("order-draft-title").and_then(|title| title.text_content()) {
            focus("order-draft-title");
        }
        return;
    }
    if place == 1 {
        html.push_str(&format!(
            "<section class=\"duty-group\"><h3>高仓 · 备粮</h3><p class=\"crew-status\">实存 {:.0}／{:.0} 石</p><ul>{}{}</ul></section>",
            desk.reserve, city.reserve_capacity(), field_order_line(Task::StoreGrain, city, watch, desk),
            field_order_line(Task::OpenReserve, city, watch, desk)
        ));
    }
    for group in duty_groups(place) {
        let mut rows = String::new();
        for id in group.orders {
            let Some(order) = ORDERS.iter().find(|order| order.id == *id) else { continue; };
            let spec = watch::spec(order.id);
            let label = order_lack(city, watch, order, None)
                .map(str::to_owned)
                .unwrap_or_else(|| if spec.lane == group.primary {
                    format!("{}小时", spec.hours)
                } else {
                    format!("{} · {}小时", spec.lane.word(), spec.hours)
                });
            rows.push_str(&format!(
                "<li><button class=\"order-line\" data-act=\"order-draft\" data-id=\"{}\">\
                 <span class=\"order-name\">{}</span><small>{}</small></button></li>",
                order.id, order.name, label
            ));
        }
        html.push_str(&format!(
            "<section class=\"duty-group\"><h3>{}</h3><p class=\"crew-status\">{}</p><ul>{}</ul></section>",
            group.title, crew_status(watch, group.primary), rows
        ));
    }
    set_html("orders", &html);
}

fn draft_html(city: &City, watch: &Watch, desk: &Desk, od: &OrderDef, bank: Option<usize>) -> String {
    let spec = watch::spec(od.id);
    let mut cost = Vec::new();
    let silver = city.order_silver(od.id);
    if silver > 0.0 {
        cost.push(format!("银 {:.0} 两", silver));
    }
    if od.grain > 0.0 {
        cost.push(format!("粮 {:.0} 石", od.grain));
    }
    if od.labor > 0.0 {
        cost.push(format!("夫役 {:.0} 人", od.labor));
    }
    if od.morale > 0.0 {
        cost.push(format!("民心 -{:.0}", od.morale));
    }
    let cost = if cost.is_empty() { "一道差令".to_string() } else { format!("一道差令 · {}", cost.join(" · ")) };
    let fx = match od.id {
        "granary" if city.midseason_relief => format!("粜粮千四百石 · 预计得银 {:.0} 两。压低米价，给粮铺补最多五日周转粮。商贾信任降 5。", city.sell_gain()),
        "granary" => format!("粜粮千四百石 · 得银 {:.0}", city.sell_gain()),
        "buygrain" if city.civic_pressure => "2,200 石到岸后入主仓。商贾的购粮约若在期内办成，另有搭船米补粮铺。".into(),
        "buygrain" => format!("籴粮二千二百石 · 银 {:.0}", city.buy_cost()),
        "medicine" if city.midseason_relief => format!(
            "回报时加诊最多 {} 人。眼下有 {} 人待诊。疫势最多减 20，民心添 3。",
            crate::game::CLINIC_EXTRA_CARE, city.clinic_waiting
        ),
        "buyfascines" => format!("买回三垛秸料 · 料价随米价（今 {:.0} 两）", city.order_silver("buyfascines")),
        "dike" if city.fac("河工") < 28.0 || city.day < city.polity.work_slow => "河工离心，这次加高幅度会明显减少；新土仍会藏患。".to_string(),
        "dike" => "堤愈高，增筑见效愈薄；同一段两日内再压，新土未实，反添渗患。".to_string(),
        "dredge" => format!(
            "按眼下出工，预计退水 {:.1} 尺。挖河也削薄了旧堤，每段堤顶最多降 0.3 尺。",
            if city.day < city.polity.work_slow { 1.4 } else { 2.8 }
        ),
        "canal" => format!("按眼下河工，预计退水 {:.1} 尺。渠水入洼，城外田地受水，米价上浮，疫势加 2。", city.canal_drop(city.strategy) * 10.0),
        "porridge" => format!(
            "按棚户眼下态度，民心预计添 {}，疫势添 {}。人多集中领粥时，也要留意病坊。",
            if city.fac("流民") < 30.0 { 5 } else { 11 },
            if city.fac("流民") < 30.0 { 6 } else { 3 }
        ),
        "conscript" => format!(
            "按眼下各村出工意愿，预计添 {} 名夫役。农户信任减 8。第 12 日夜结起才查联呈条件，办结回报会注明日期。",
            city.conscript_yield()
        ),
        "levy" => {
            let (silver, grain) = city.next_levy_yield();
            let fatigue = if city.levy_yield_declines() { "。重复劝分会逐次短收" } else { "" };
            format!("按富户今日的交情，预计收银 {} 两、粮 {} 石{fatigue}。士绅信任减 12。", fmt_n(silver), fmt_n(grain))
        }
        "relocate" => format!(
            "按现有人口，预计再安置约 {} 人。提前迁人可减决口伤亡；人多挤在高地，候诊可能增多。",
            fmt_n((city.pop * 0.10).round().min((city.pop - city.sheltered).max(0.0)))
        ),
        "sacrifice" => "民心 +8；河工分胙守夜，两日内隐患少长。".to_string(),
        "relief" if city.court < 45.0 => format!(
            "朝誉满 45 方可递奏。最早第 {} 日，差房办八小时。", city.relief_eligible_day()
        ),
        "relief" => {
            let (grain, silver, tier) = crate::game::relief_amount(city.court);
            format!("最早第 {} 日可请赈。照当前朝誉，{tier}，预计粮 {} 石、银 {} 两。以回报时朝誉核定，到账时扣朝誉 9。",
                city.relief_eligible_day(), fmt_n(grain), fmt_n(silver))
        }
        "tribute" => format!("渡船回报时朝誉 +{:.0}", city.tribute_court_gain()),
        _ => od.fx.to_string(),
    };
    let mut field = String::new();
    let target = bank.map_or("", |i| {
        let sec = &city.sections[i];
        field = format!(
            "<p class=\"dispatch-context\">{}。堤顶 {:.2} 丈，折算水势 {:.2} 丈。堤身浸透 {:.0}／100。</p><p class=\"dispatch-context\">{} {}</p>",
            clearance_label(city.bank_clearance(i)), sec.dike, city.pressure(i), sec.wet, city.bank_head_components(i), city.bank_wear_reading(i)
        );
        SEC_NAMES[i]
    });
    let lack = order_lack(city, watch, od, bank);
    let timing = if watch.busy(spec.lane) {
        crew_status(watch, spec.lane)
    } else if lack.is_some() {
        "尚未派出".into()
    } else {
        format!("现在发令，预计{}", arrival(watch, watch.time + spec.hours))
    };
    let warning = lack.map_or(String::new(), |reason| format!("<p class=\"dispatch-warning\">{}</p>", reason));
    let usual = city.order_silver_for_strategy(od.id, 0);
    let policy = match (city.strategy, od.id) {
        (1, "dike") => format!("徙民让水 · 同等人情下，增筑工价 {} → {} 两。", fmt_n(usual), fmt_n(silver)),
        (2, "canal") => format!("开渠分洪 · 工价 {} → {} 两，预计退水 {:.1} → {:.1} 尺。",
            fmt_n(usual), fmt_n(silver), city.canal_drop(0) * 10.0, city.canal_drop(2) * 10.0),
        (3, "dike") => "缮完故堤 · 同等工况下，加高成效多两成，新土新增的隐患减半。".into(),
        _ => String::new(),
    };
    let staffing = if city.civic_pressure && (28.0..44.0).contains(&city.fac("河工"))
        && matches!(od.id, "dike" | "canal") {
        " 河工出力不足，本次成效约少一成半。"
    } else { "" };
    let policy = if policy.is_empty() && staffing.is_empty() { policy }
        else { format!("<p class=\"strategy-effect\">{policy}{staffing}</p>") };
    let balance = draft_balance(city, silver, od.grain);
    let alternative = match od.id {
        "dike" | "inspect" => bank.map(Task::Brace),
        "porridge" => Some(Task::ServePorridge),
        "medicine" => Some(Task::SplitQueue),
        _ => None,
    };
    let alternative = alternative.map_or(String::new(), |task| {
        format!("<section class=\"dispatch-evidence\"><h4>{}</h4>{}<ul>{}</ul></section>",
            match task { Task::Brace(_) => "先看堤脚", _ => "先问棚户" },
            field_evidence(task, city, watch, desk), field_order_line(task, city, watch, desk))
    });
    format!(
        "<section class=\"dispatch-draft\" aria-labelledby=\"order-draft-title\">\
         <h3 id=\"order-draft-title\" tabindex=\"-1\">{}{}</h3>{}\
         <dl><div><dt>交办</dt><dd>{} · {}小时</dd></div>\
         <div><dt>支用</dt><dd>{}</dd></div><div><dt>回报</dt><dd>{}</dd></div></dl>\
         <p class=\"dispatch-effect\">{}</p>{policy}{balance}<div class=\"dispatch-impact\">{}</div>{}\
         <div class=\"dispatch-actions\"><button data-act=\"order-cancel\">暂不发令</button>\
         <button class=\"seal-order\" data-act=\"order-stamp\"{}>落签发令</button></div>{}</section>",
        target, od.name, field, spec.lane.word(), spec.hours, cost, timing,
        fx, fac_html(od.fac), warning, if lack.is_none() { "" } else { " disabled" }, alternative,
    )
}

fn draft_balance(city: &City, silver: f64, grain: f64) -> String {
    let mut remaining = Vec::new();
    if silver > 0.0 && silver <= city.silver {
        remaining.push(format!("库银余 {} 两", fmt_n(city.silver - silver)));
    }
    if grain > 0.0 && grain <= city.grain {
        remaining.push(format!("主仓余 {} 石（{}）", fmt_n(city.grain - grain), grain_cover(city.grain - grain, city)));
    }
    if remaining.is_empty() { String::new() }
    else { format!("<p class=\"draft-balance\">发令后{}。</p>", remaining.join("，")) }
}

fn field_order_line(task: Task, city: &City, watch: &Watch, desk: &Desk) -> String {
    let label = watch.field_lack(task, city, desk)
        .map_or_else(|| format!("{} · {}小时", watch::field_lane(task).unwrap().word(), task.hours()), str::to_owned);
    format!(
        "<li><button type=\"button\" class=\"order-line\" data-act=\"field-plan\" data-id=\"{}\" data-i=\"{}\">\
         <span class=\"order-name\">{}</span><small>{label}</small></button></li>",
        task.action_id(), task.bank().unwrap_or(0), task.name()
    )
}

fn field_evidence(task: Task, city: &City, watch: &Watch, desk: &Desk) -> String {
    let Some(check) = task.prerequisite() else { return String::new(); };
    if let Some((time, report)) = desk.observation(check).filter(|_| desk.unavailable(check, city).is_some()) {
        return format!("<p><b>今日 {:02}:00</b> · {}</p>", time % 24, report);
    }
    let busy = watch.busy(Lane::Magistrate);
    format!(
        "<p>{}</p><button type=\"button\" class=\"field-check\" data-act=\"field-check\" data-id=\"{}\" data-i=\"{}\"{}>{} · 1小时</button>",
        if busy { "等你办完手上的事再查。各班照常办差。" } else { "需今日现场核验，会占用你一小时。" },
        check.action_id(), check.bank().unwrap_or(0), if busy { " disabled" } else { "" }, check.name()
    )
}

fn field_draft(city: &City, watch: &Watch, desk: &Desk, task: Task) -> String {
    let lane = watch::field_lane(task).expect("现场差事须有经办班房");
    let delta = task.cost();
    let mut costs = vec!["一道差令".to_string()];
    for (amount, unit) in [(-delta.silver, "两银"), (-delta.grain, "石粮"), (-delta.labor, "名夫役")] {
        if amount > 0.0 { costs.push(format!("{amount:.0} {unit}")); }
    }
    let effect = match task {
        Task::Brace(_) => "压实险脚，缓解渗漏和浸软。堤顶维持原高。已成口门时应堵口。",
        Task::StoreGrain => "三百石转入高仓，主仓受淹时单独留存。今夜口粮须先留足。",
        Task::OpenReserve => "将高仓现存的粮全部拨回主仓，供日常取用。",
        Task::ServePorridge => "给赈棚添一锅急粥，应对眼下的供食压力。民心 +2，流民 +3。",
        Task::SplitQueue if city.midseason_relief => "多设两处队列。疫势立即 −3，三夜内积水与拥挤带来的新增候诊人数约减半。",
        Task::SplitQueue if city.livelihood_watch => "多设两处队列。疫势立即 −3，今夜起三夜减轻积水和拥挤造成的额外传播。",
        Task::SplitQueue => "多设两处队列，减少领粥时的接触。疫势立即 −3。",
        _ => unreachable!("核验不走拟批"),
    };
    let lack = watch.field_lack(task, city, desk);
    let timing = if watch.busy(lane) { crew_status(watch, lane) }
        else if lack.is_some() { "尚未派出".into() } else { arrival(watch, watch.time + task.hours()) };
    let warning = lack.map_or(String::new(), |reason| format!("<p class=\"dispatch-warning\">{reason}</p>"));
    let balance = draft_balance(city, -delta.silver, -delta.grain);
    let evidence = field_evidence(task, city, watch, desk);
    let evidence = if evidence.is_empty() { String::new() }
        else { format!("<section class=\"dispatch-evidence\"><h4>核验口报</h4>{evidence}</section>") };
    format!(
        "<section class=\"dispatch-draft\" aria-labelledby=\"order-draft-title\">\
         <h3 id=\"order-draft-title\" tabindex=\"-1\">{}</h3>\
         <dl><div><dt>交办</dt><dd>{} · {}小时</dd></div><div><dt>支用</dt><dd>{}</dd></div>\
         <div><dt>回报</dt><dd>{timing}</dd></div></dl><p class=\"dispatch-effect\">{effect}</p>{balance}\
         {evidence}{warning}<div class=\"dispatch-actions\"><button data-act=\"order-cancel\">暂不发令</button>\
         <button class=\"seal-order\" data-act=\"order-stamp\"{}>落签发令</button></div></section>",
        task.field_subject(), lane.word(), task.hours(), costs.join(" · "),
        if lack.is_none() { "" } else { " disabled" }
    )
}

fn fac_html(fac: &[(&str, f64)]) -> String {
    fac.iter()
        .map(|(n, v)| {
            format!(
                "<span class=\"{}\">{} {:+}</span>",
                if *v > 0.0 { "fp" } else { "fm" },
                n,
                v
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

fn faction_agenda(i: usize) -> (&'static str, &'static str) {
    match i {
        0 => ("米价稳、租子收得上", "私仓与乡里的佃户"),
        1 => ("田里留得住丁壮", "丁壮与乡间粮道"),
        2 => ("船脚与粮行有赚", "粮行、船户与现银"),
        3 => ("一口粥、一处干棚", "人多，能围住粮行与衙门"),
        _ => ("料钱与工钱不欠", "堤上的手艺与夜班"),
    }
}

/// 五方此刻给县里的实惠或掣肘。数字背后的东西，要说给玩家听。
fn faction_effect(city: &City, i: usize) -> String {
    let v = city.factions[i].value;
    let perk = match i {
        0 if v > 62.0 => "肯出面张罗，加筑工价减一成五",
        0 if v < 30.0 => "富户哭穷，劝分只得一半",
        1 if v > 62.0 => "按册出丁，征夫多得十人",
        1 if v < 30.0 => "壮丁躲役，征夫只来老弱",
        2 if v > 62.0 => "船料顺手，浚河、开渠、籴粮各减一成",
        2 if v < 30.0 => "闭铺抗税，商税折三成五",
        3 if v > 60.0 => "肯听招呼，棚户疫气稍敛",
        3 if v < 28.0 => "棚户离心，疫气更重",
        4 if v > 62.0 => "肯卖力气，加筑多一成二、隐患略少",
        4 if v < 28.0 => "出工不出力，加筑只剩六成",
        _ => "此时尚无异动",
    };
    let domineer = match i {
        0 if v > 78.0 => "；但沈家包揽田赋，县里商税只收八成八",
        2 if v > 78.0 => "；但粮行独大，籴粮反贵一成八、平粜少一成",
        4 if v > 78.0 => "；但工价听河工的，加筑、浚河、开渠贵一成二",
        _ => "",
    };
    let livelihood = match i {
        2 if city.civic_pressure && v < 42.0 => "；粮行不肯垫脚钱，铺面补粮更慢",
        2 if city.civic_pressure && (62.0..=78.0).contains(&v) => "；粮行另行周转，铺面补粮更快",
        4 if city.civic_pressure && (28.0..44.0).contains(&v) => "；加筑及开渠成效少一成半",
        _ => "",
    };
    format!("{perk}{domineer}{livelihood}")
}

fn thread_html(city: &City) -> String {
    const NAMES: &[(&str, &str)] = &[
        ("ev_crowded", "城内拥挤"),
        ("ev_gate_cry", "城外哭声"),
        ("ev_new_river", "新堤未实"),
        ("ev_levied", "富户闭市"),
        ("ev_sold_high", "米出城门"),
        ("ev_bribe", "程仪之债"),
        ("ev_favor_debt", "人情债"),
    ];
    if city.threads.is_empty() {
        return String::new();
    }
    let mut s = String::from("<div class=\"flabel\">未了之事</div><div class=\"threads\">");
    let mut awaiting: Vec<_> = city.threads.iter().collect();
    awaiting.sort_by_key(|t| t.due);
    for t in awaiting {
        let chapter = events::chapter_pending(t.id);
        let label = NAMES.iter().find(|(id, _)| *id == t.id).map(|(_, l)| *l)
            .or(chapter).unwrap_or("旧事");
        let left = t.due.saturating_sub(city.day);
        let when = if chapter.is_some() && left > 1 { format!("第{}日", t.due) }
            else if left <= 1 { "将起".into() } else if left <= 4 { "近日".into() } else { "数日后".into() };
        s.push_str(&format!("<span class=\"thr\">{}<i>{}</i></span>", label, when));
    }
    s.push_str("</div>");
    s
}

fn rain_word(v: f64) -> &'static str {
    match v {
        r if r >= 0.88 => "倾盆",
        r if r >= 0.76 => "暴雨",
        r if r >= 0.62 => "大雨",
        r if r >= 0.48 => "中雨",
        r if r >= 0.34 => "细雨",
        _ => "微雨",
    }
}

fn rain_cls(v: f64) -> &'static str {
    if v >= 0.76 {
        "r3"
    } else if v >= 0.55 {
        "r2"
    } else {
        "r1"
    }
}

fn forecast_html(city: &City) -> String {
    let (cls, tag) = if city.report > 0 { ("fc sure", "塘报") } else { ("fc", "占验") };
    let mut s = format!("<div class=\"{}\"><span class=\"tag\">{}</span>", cls, tag);
    for (k, v) in city.forecast.iter().enumerate() {
        let name = match k {
            0 => "明日",
            1 => "后日",
            _ => "三日",
        };
        s.push_str(&format!(
            "<span class=\"fd\">{}<b class=\"{}\">{}</b></span>",
            name,
            rain_cls(*v),
            rain_word(*v)
        ));
    }
    s.push_str("</div>");
    s
}

/// 一张人物卡：小像、身份、所求，外加一条可查的星图词。
pub fn cast_html(p: &Persona) -> String {
    let term = if p.term.is_empty() {
        String::new()
    } else {
        format!(
            "<p class=\"cast-terms\">话里绕不开 <button type=\"button\" class=\"gloss-inline\" data-gloss-term=\"{}\" title=\"在星图里查看『{}』\">{}</button>。</p>",
            p.term, p.term, p.term
        )
    };
    format!(
        "<div class=\"cast-intro\" data-camp=\"{}\"><div class=\"cast-art\">{}</div>\
         <div class=\"cast-meta\"><div class=\"cast-role\">{}</div><div class=\"cast-name\">{}</div>\
         <p class=\"cast-line\">{}</p>{}</div></div>",
        p.camp,
        crate::cast::bust(p),
        p.role,
        if p.who == "船娘" { "许三娘" } else { p.who },
        p.stance,
        term
    )
}

pub fn show_cast(who: &str) {
    let p = crate::cast::find(who);
    set_html("cast-inner", &cast_html(p));
    show("cast-pop", true);
}

pub fn hide_cast() {
    show("cast-pop", false);
}

fn render_story_map(id: &str) {
    if matches!(id, "xiangfu_reports" | "xiangfu_watch" | "xiangfu_verify" | "xiangfu_wait") {
        show("m-atlas", true);
        if let Some(panel) = el("m-atlas") {
            if panel.query_selector("[data-water-preview]").ok().flatten().is_none() {
                panel.set_inner_html(
                    "<button type=\"button\" class=\"water-preview\" data-atlas-open=\"waters\" data-water-preview \
                     aria-haspopup=\"dialog\" aria-label=\"展开两路来水图：黄河与沁河汇流，流向祥符河段\">\
                     <span class=\"water-expand\">看大图 ↗</span></button>",
                );
            }
        }
        return;
    }
    let map = match id {
        "opening" | "strategy_briefing" => Some(("opening", "展开师爷案上的祥符图", "馆藏原图 · 南在上，北在下")),
        "xiangfu_names" => Some(("names", "看三十一堡与张家湾", "同一处地名 · 对照清代奏档")),
        "xiangfu_supply" => Some(("supply", "从朱仙镇到祥符", "驿道用于辨方位 · 到岸另验")),
        "peak1" => Some(("westwall", "看水从哪边冲来", "洪势逼近城墙西北角")),
        "riot" | "relief_queue" | "relief_visit" | "relief_wait" | "bandits" | "return_check" | "return_ferry" =>
            Some(("westlow", "看西洼和城墙的位置", "游戏里的低地与返村路线")),
        "village_bank" | "review" | "restart_land" =>
            Some(("westlow", "认一认城西低地", "府城方位 · 西洼为剧情地点")),
        "river" => Some(("names", "看决口与省城的方位", "三十一堡、开封府城与黄河故道")),
        _ => None,
    };
    show("m-atlas", map.is_some());
    if let Some((topic, label, caption)) = map {
        let preview = crate::folio::map_thumbnail(topic);
        set_html("m-atlas", &format!(
            "<button type=\"button\" class=\"atlas-excerpt\" data-atlas-open=\"{topic}\" aria-haspopup=\"dialog\">\
             {preview}<span><strong>{label}</strong>\
             <small>{caption}</small></span></button>",
        ));
    }
}

fn strategy_option(city: &City, index: usize, op: &events::Opt) -> String {
    let (now, afterward) = match index {
        0 => {
            let moving = ((city.pop * 0.06).round() - city.sheltered).max(0.0);
            let action = if moving > 0.0 { format!("约再安置 {} 人，撤离会使民心暂降", fmt_n(moving)) }
                else { "据现有安置册守高地，民心暂降".into() };
            (action, format!("决口伤亡额外减一成半。按当前关系，增筑一段由 {} 两变为 {} 两。",
                fmt_n(city.order_silver_for_strategy("dike", 0)), fmt_n(city.order_silver_for_strategy("dike", 1))))
        }
        1 => (format!("河水位约降 {:.1} 尺，洼地受水，市价上浮", op.d.water.abs().min((city.water - 0.6).max(0.0)) * 10.0),
            format!("照眼下关系估，日后开渠 {} 两，常例 {} 两。旧渠备妥后可多分走一股水。",
                fmt_n(city.order_silver_for_strategy("canal", 2)), fmt_n(city.order_silver_for_strategy("canal", 0)))),
        _ => {
            let height = op.d.dike.min((city.dike_cap() - city.sections[2].dike).max(0.0));
            let action = if height > 0.0 { format!("东堤增高 {:.1} 尺，新土仍要巡验", height * 10.0) }
                else { "东堤已达工高上限，只改用之后的岁修做法".into() };
            (action, "日后同等工况下，加筑成效多两成，赶筑新增的隐患减半。".into())
        }
    };
    format!("<span class=\"strategy-instant\">支银 {} 两 · {now}</span><span class=\"strategy-later\"><strong>{}</strong> {afterward}</span>", fmt_n(-op.d.silver), op.detail)
}

pub fn show_event(ev: &EventDef, city: &City, watch: &Watch, story: &Story, step: usize, known: &[&'static str]) {
    use crate::story::threads;
    let severity = crate::folio::event_severity(ev.id);
    let style = crate::folio::CardStyle::event(ev.id);
    let rhythm = style.rhythm();
    let (setup, decision) = crate::scene_briefs::event_context(ev.id);
    let setup = if setup.is_empty() { ev.body } else { setup };
    if let Some(modal) = el("modal") {
        let _ = modal.set_attribute("data-gloss-scene", ev.id);
        let _ = modal.set_attribute("data-rhythm", rhythm);
    }
    let strategy_sheet = ev.id == events::STRATEGY_BRIEFING.id;
    show("strategy-close", strategy_sheet);
    show("river-decision-help", ev.id == "river");
    // 每一场戏都挂在同一根轴上：离下一场汛峰还有几日。
    let mut kicker = ev.kicker.to_string();
    if let Some(c) = city.crest_outlook(watch.hour()) {
        if c.peak_in <= 6 {
            let when = if c.peak_in == 0 {
                "汛峰今日".to_string()
            } else {
                format!("汛峰 {} 日后", c.peak_in)
            };
            kicker = format!("{} · {}", ev.kicker, when);
        }
    }
    set_text("m-kicker", &kicker);
    set_text("m-title", ev.title);
    if step == 0 {
        if let Some(button) = el("event-story-map") {
            let _ = button.set_attribute("data-story-map", ev.id);
        }
        set_text("m-style-name", style.label());
        set_text("m-style-cue", style.cue());
        let thread = threads::event(ev.id);
        set_text("m-thread", thread.map_or("", threads::Thread::name));
        show("m-thread", thread.is_some());
        let trail = threads::event_trail(ev.id, city, story);
        let previous = if trail.is_some() { None } else { threads::event_context(ev.id, city, story) };
        set_html("m-story-trail", &trail.map(crate::folio::story_trail)
            .unwrap_or_else(|| crate::folio::scene_sequence(setup, previous.as_deref(), decision)));
        if let Some(panel) = el("m-story-trail") { let _ = panel.remove_attribute("hidden"); }
        set_html("m-seal", &severity.stamp());
        let plate = crate::folio::event(ev.id);
        let bank = match ev.id {
            "opening" | "strategy_briefing" => Some(2),
            "peak1" => Some(0),
            "crack" => Some(1),
            _ => None,
        };
        let picture = crate::folio::picture(plate);
        let readings = crate::folio::situation_on_bank(plate, city, bank);
        let folio = if matches!(rhythm, "note" | "audit") {
            format!("{picture}<details class=\"event-scene-notes\"><summary>本局读数</summary>{readings}</details>")
        } else {
            format!("{picture}{readings}")
        };
        set_html("m-folio", &folio);
    }
    let record_ids = crate::scene_briefs::archive_ids(ev.id);
    let has_evidence = !record_ids.is_empty() || !ev.source.is_empty();
    if step == 0 && has_evidence {
        let links = record_ids.iter().map(|id| format!(
            r#"<button type="button" class="gloss-chip" data-archive="{id}" aria-haspopup="dialog">查看影印 · {id}</button>"#
        )).collect::<String>();
        let note = if !record_ids.is_empty() || events::chapter_pending(ev.id).is_some() {
            format!(r#"<p>{}</p><div class="event-source-links">{links}</div>"#, ev.source)
        } else {
            let epigraph = if ev.quote.is_empty() { String::new() }
                else { format!(r#"<details class="old-epigraph"><summary>旧题引 · 供检索</summary><p>{}</p></details>"#, ev.quote) };
            format!("<p>本幕对白、抉择和本局结果为剧情设计。以下是原版记录的取材线索，原句与篇卷仍以校核表为准。</p><p>{}</p>{epigraph}", ev.source)
        };
        set_html("m-evidence-note", &note);
        if let Some(details) = el("m-evidence") { let _ = details.remove_attribute("open"); }
    }
    show("m-evidence", has_evidence);
    let opening = ev.id == "opening";
    let beats = if opening { Vec::new() } else { events::beats(ev.id, known) };
    let revealed = events::spoken_step(&beats, step);
    let end = revealed + 1 >= beats.len();
    if step == 0 {
        let exhibits = crate::scene_briefs::event_exhibits(ev.id);
        show("m-documents", exhibits.is_some());
        if let Some(items) = exhibits {
            set_html("m-documents", &crate::folio::work_papers("现场单据", items));
        }
    }
    let reading = if strategy_sheet {
        format!("库银 {} 两 · 东堤{} · 已安置 {} 人", fmt_n(city.silver), clearance_label(city.bank_clearance(2)), fmt_n(city.sheltered))
    } else { String::new() };
    set_text("m-body", &reading);
    show("m-body", !reading.is_empty());
    render_story_map(ev.id);

    let mut dlg = String::new();
    for (index, beat) in beats.iter().enumerate().take(revealed + 1) {
        let events::Beat::Line(line) = beat else { continue; };
        let person = crate::cast::find(line.who);
        let past = if index < revealed { " past" } else { "" };
        let name = if line.who == "船娘" { "许三娘" } else { line.who };
        dlg.push_str(&format!(
            r#"<div class="dlg{past}" data-camp="{}"><div class="dlg-who"><span class="who">{name}</span><small class="dlg-role">{}</small>
             <button type="button" class="thumb" data-act="cast" data-id="{}" aria-label="看{name}的来历">{}</button></div><p>{}</p></div>"#,
            line.camp, person.role.rsplit(" · ").next().unwrap_or(person.role), line.who,
            crate::cast::bust(person), line.text,
        ));
    }
    if !end {
        let skip = if rhythm == "response" { "直接看处置" } else { "跳至决断" };
        dlg.push_str(&format!(
            r#"<div class="dlg-next"><button class="next" data-act="dlgnext" data-i="1">接着听 ▸</button>
             <button class="skip" data-act="dlgskip">{skip}</button></div>"#
        ));
    }
    set_html("m-dlg", &dlg);
    set_text("m-brief", decision);
    show("m-brief", end && !decision.is_empty());
    let mut o = String::new();
    if end {
        for (i, op) in ev.opts.iter().enumerate() {
            let lack=events::option_lack(city, ev, i, watch);
            let assignment = events::work(ev, i);
            let note = crate::scene_briefs::event_actions(ev.id).and_then(|notes| notes.get(i)).copied().unwrap_or(op.detail);
            let detail = if strategy_sheet {
                strategy_option(city, i, op)
            } else {
                let timing = assignment.map_or_else(String::new, |(lane, hours, _)|
                    format!(r#"<span class="decision-timing">{}领差 · {hours} 小时回报</span>"#, lane.word()));
                let reason = threads::event_choice(ev.id, i, city)
                    .map_or_else(String::new, |text| format!(r#"<span class="decision-reason">{text}</span>"#));
                format!(r#"<span class="decision-action">{note}</span>{reason}{timing}"#)
            };
            let obstacle = lack.map_or_else(String::new, |reason| {
                let text = assignment.and_then(|(lane, _, _)| watch.active(lane))
                    .map_or_else(|| reason.to_string(), |job| format!("{reason} · {}，{}", job.name(), arrival(watch, job.due)));
                format!(r#"<span class="decision-obstacle">{text}</span>"#)
            });
            // On a copy, the same event code applies conditional effects and bounds.
            // A scheduled order shows its projected net outcome at report time.
            let metrics = if strategy_sheet || lack.is_some() {
                String::new()
            } else {
                let mut projected = city.clone();
                events::choose(&mut projected, ev, i);
                crate::folio::decision_changes(city, &projected)
            };
            o.push_str(&format!(
                "<button class=\"opt\" data-act=\"opt\" data-i=\"{}\"{}><div class=\"ol\">{}</div>\
                 <div class=\"od\">{detail}{metrics}<span class=\"ofac\">{}</span>{obstacle}</div></button>",
                i,
                if lack.is_none() { "" } else { " disabled" },
                if opening { op.label.split_once('：').map_or(op.label, |(_, text)| text) } else { op.label },
                fac_html(op.fac)
            ));
        }
        if events::cannot_answer(city, ev, watch) {
            o.push_str(&format!(r#"<button class="opt" data-act="opt" data-i="{}"><div class="ol">批个「缓」</div><div class="od">眼下手里没有这笔钱粮或人手 · 民心 −4，朝誉 −1</div></button>"#,ev.opts.len()));
        }
    }
    set_html("m-opts", &o);
    show("modal", true);
    if let Some(card) = el("m-dlg").and_then(|e| e.closest(".card").ok().flatten()) {
        card.set_scroll_top(if step > 0 { card.scroll_height() } else { 0 });
    }
}

pub fn hide_event() {
    show("modal", false);
}

/// 自选练习从界面帮助打开。
pub const LEAD_LEN: usize = 7;

pub fn lead(done: &[bool; LEAD_LEN], watch: &Watch, city: &City, desk: &Desk) {
    let day = city.day;
    let need = city.daily_grain_need();
    let transfer = -Task::StoreGrain.cost().grain;
    set_text("practice-grain-balance", &format!("主仓 {} 石 · {}", fmt_n(city.grain), grain_cover(city.grain, city)));
    set_text("practice-grain-example", &format!(
        "今夜约用 {} 石。口粮天数按当前人口估算。把 {} 石从主仓转入高仓，能另留 {:.1} 日应急口粮。高仓现存 {} 石。",
        fmt_n(need), fmt_n(transfer), transfer / need.max(1.0), fmt_n(desk.reserve)
    ));
    set_text("practice-silver-balance", &format!("库银 {} 两", fmt_n(city.silver)));
    set_text("practice-silver-example", &format!(
        "照眼下粮价，去外埠买一船粮需 {} 两，船回后可入库 2,200 石。给一段堤加高需 {} 两，还要调河工。",
        fmt_n(city.buy_cost()), fmt_n(city.order_silver("dike"))
    ));
    const ITEMS: [(&str, &str, &str, u32); LEAD_LEN] = [
        ("给险段加筑", "堤上", "先比水位与堤顶，再给一段堤落签加筑。河工回报堤顶抬高后，这件练习才算办完。", 1),
        ("清点仓粮", "衙内", "亲点一回要一小时。点完就能看存粮还能供几日。", 1),
        ("查赈棚供食与疫势", "市井", "走访粥棚，看供食压力和疫势，再决定是否添粥或分队。", 2),
        ("听一家开价", "衙内 · 五方议事", "先看对方能给什么，再看官府要付什么。立约前可以换一家谈。", 2),
        ("买一封塘报", "衙内 · 差房", "对照银钱和送达时辰。收到回报，才能用较准的水情排班。", 3),
        ("留三百石应急粮", "衙内", "亲自清点仓粮，留足今夜用粮，再发差令让差房运三百石入高仓。", 4),
        ("签第一张约", "衙内 · 五方议事", "先看对方给多少、县里到期要办完什么。把能兑现的约写进约簿。", 5),
    ];
    let pending = [
        watch.active(Lane::Dike).filter(|job| matches!(job.work, Work::Order(order) if order.def.id == "dike")),
        watch.active(Lane::Magistrate).filter(|job| matches!(job.work, Work::Personal(Task::CountGrain))),
        watch.active(Lane::Magistrate).filter(|job| matches!(job.work, Work::Personal(Task::VisitShelter))),
        None,
        watch.active(Lane::Office).filter(|job| matches!(job.work, Work::Order(order) if order.def.id == "report")),
        watch.active(Lane::Office).filter(|job| matches!(job.work, Work::FieldOrder(Task::StoreGrain)))
            .or_else(|| watch.active(Lane::Magistrate).filter(|job| matches!(job.work, Work::Personal(Task::StoreGrain)))),
        None,
    ];
    let guide_action = |i| if i == 5 { ("field-guide", "store") } else { ("lead-go", "guide") };
    let mut list = String::new();
    for (i, (name, place, instruction, from)) in ITEMS.iter().enumerate() {
        let class = if done[i] { "done" } else { "" };
        let tag = if done[i] { "已办".to_string() } else if pending[i].is_some() {
            "等回报".to_string()
        } else if day < *from { format!("建议第{from}日") } else { "可办".to_string() };
        let disabled = if done[i] || pending[i].is_some() { " disabled" } else { "" };
        let (route, target) = guide_action(i);
        list.push_str(&format!(
            "<li class=\"lead-item {class}\"><button type=\"button\" data-act=\"{route}\" data-id=\"{target}\" data-i=\"{i}\"{disabled}>\
             <i aria-hidden=\"true\"></i><b>{name}</b><em>{tag}</em><small>{place}</small><span>{instruction}</span></button></li>"
        ));
    }
    set_html("lead-list", &list);
}

/// 摊开现场核验折页，供七日指引定位。
pub fn open_personal(target: &str) {
    if let Some(fold) = el("personal-fold") {
        let _ = fold.set_attribute("open", "");
    }
    if let Some(board) = el("personal-board") {
        let _ = board.set_attribute("data-guide-target", target);
        board.scroll_into_view();
    }
}


pub fn intro(resume: Option<(u32, u32)>, confirm_new: bool, note: &str) {
    if let Some(veil) = el("veil") {
        let _ = veil.class_list().add_1("home-veil");
        let _ = veil.remove_attribute("data-ending");
    }
    let resume = resume.map_or(String::new(), |(day, time)| format!(
        "<button data-act=\"resume\">续办第 {} 日 · {:02}:00</button>",
        day, time % 24,
    ));
    let start = if confirm_new { "<button data-act=\"new-run\">确认新开一局</button>" }
        else if resume.is_empty() { "<button data-act=\"start\">入城视事</button>" }
        else { "<button class=\"trial\" data-act=\"start\">另开一局</button>" };
    set_html("veil-inner", &format!(
        "<div class=\"epi\">道光二十一年 · 河南祥符</div>\
         <h1 aria-label=\"百日雨·黄河治水模拟器\">百日雨<span class=\"game-title-sub\">黄河治水模拟器</span></h1>\
         <p class=\"lead\">你是祥符知县顾衡，县衙就设在河南省城开封。五更未过，黄河涨了。门房还没点灯，报信的人已经敲了三下门。</p>\
         <div class=\"home-actions\">{resume}{start}</div>\
         <div class=\"home-secondary\">\
           <button type=\"button\" data-lead-open aria-haspopup=\"dialog\" aria-controls=\"lead-dialog\">新手指引</button>\
           <details class=\"home-extras\"><summary>查阅与试演</summary><div class=\"home-extras-body\">\
             <nav class=\"home-reading\" aria-label=\"查阅\"><button type=\"button\" data-story-map=\"\" aria-haspopup=\"dialog\">剧情星图</button><button type=\"button\" data-gloss-launch aria-haspopup=\"dialog\">河防星图</button><button type=\"button\" data-archive aria-haspopup=\"dialog\">史料志</button><button type=\"button\" data-verification-open aria-haspopup=\"dialog\" aria-controls=\"verification-dialog\">作品核验</button></nav>\
             <div class=\"trial-list\" role=\"group\" aria-label=\"独立试演\"><button class=\"trial\" data-act=\"gate-demo\">南门抢险</button><button class=\"trial\" data-act=\"demo\">料船与合龙</button><button class=\"trial\" data-act=\"neighbor-demo\">三县来函</button></div>\
           </div></details>\
         </div>\
         <p class=\"home-save-note\" id=\"home-save-note\" role=\"status\"></p>",
    ));
    set_text("home-save-note", note);
    show("veil", true);
}

pub fn ending(city: &City, e: &Ending, accords: &Accords, story: &crate::story::Story) {
    if let Some(veil) = el("veil") {
        let _ = veil.class_list().remove_1("home-veil");
        let _ = veil.set_attribute("data-ending", if e.win { "held" } else { "loss" });
    }
    let unsettled = accords.active.iter().flatten().count();
    let promises = if accords.kept + accords.broken + unsettled as u32 > 0 {
        format!("<p class=\"tale\">五方交接簿 · 兑现 {} 约，失期 {} 约，待销 {} 约。</p>", accords.kept, accords.broken, unsettled)
    } else { String::new() };
    let records = [
        (e.win && city.breach == 0, "守堤百日"),
        (city.breach > 0 && city.mouth == 3, "封口验漏"),
        (accords.sides_kept() >= 3, "三方守约"),
    ];
    let earned = records.into_iter().filter(|(met, _)| *met)
        .map(|(_, name)| format!("<li>{name}</li>")).collect::<String>();
    let achievements = if earned.is_empty() { String::new() } else {
        format!("<ul class=\"end-records\" aria-label=\"本局成就\">{earned}</ul>")
    };
    set_html(
        "veil-inner",
        &format!(
            "<div class=\"epi\">第 {} 日 · {}</div>\
             <h1>{}</h1>\
             <div class=\"rank\">史评 · {}</div>\
             <div class=\"stats\">\
               <div><b>{}</b><span>在城人口</span></div>\
               <div><b>{}</b><span>殁者</span></div>\
               <div><b>{}</b><span>决口</span></div>\
             </div>\
             <p class=\"tale\">{}</p>\
             {}{}{}\
             <p class=\"tale end-note\">累计迁出 {} 人。民心 {:.0}，朝誉 {:.0}。</p>\
             <div class=\"folio-ending-actions\"><button type=\"button\" data-act=\"county-book\" aria-haspopup=\"dialog\">翻阅本局回执</button>\
             <button type=\"button\" data-tour-open=\"ending\" aria-haspopup=\"dialog\">怎么看结报</button>\
             <button type=\"button\" data-act=\"restart\">再守一夏</button></div>",
            DAYS.min(city.day),
            if e.win { "雨止" } else { "县务结报" },
            e.title,
            e.rank,
            fmt_n(city.pop),
            fmt_n(city.dead),
            city.breach,
            e.tale,
            promises,
            achievements,
            story.handover(city.day),
            fmt_n(city.departed),
            city.morale,
            city.court
        ),
    );
    show("modal", false);
    show("veil", true);
}

pub fn hide_veil() {
    show("veil", false);
}
