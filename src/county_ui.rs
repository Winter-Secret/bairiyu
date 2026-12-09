use std::fmt::Write;

use wasm_bindgen::{JsCast, JsValue};

use crate::archives;
use crate::cast;
use crate::folio;
use crate::game::City;
use crate::story::{self, Case, Status, Story, CASES, PLACES};
use crate::ui::{el, set_html, show};
use crate::watch::Watch;

pub fn render(story: &Story, watch: &Watch, place: u8, visible: bool) {
    show("county-board", visible);
    if !visible { return; }

    let mut cases = CASES.iter().filter_map(|case| match story.state(case) {
        Status::Open { due } => Some((case, due)),
        _ => None,
    }).collect::<Vec<_>>();
    cases.sort_by_key(|(case, due)| (case.place != place, *due));
    let mut html = String::new();
    for (case, due) in &cases {
        let urgent = due.saturating_sub(watch.time) <= 8;
        let actor = if case.actor == "船娘" { "许三娘" } else { case.actor };
        let _ = write!(html,
            "<button type=\"button\" id=\"county-lead-{0}\" class=\"county-lead{1}\" data-act=\"county-open\" data-i=\"{0}\" aria-haspopup=\"dialog\"><span>{2} · {3}</span><strong>{4}</strong><small>{5}</small></button>",
            case.id, if urgent { " urgent" } else { "" }, PLACES[case.place as usize], actor, case.title, due_text(*due),
        );
    }
    if cases.is_empty() {
        html.push_str("<span class=\"county-empty\">暂无人等批。可照常巡堤、查仓或走访粥棚。</span>");
    }
    set_html("county-leads", &html);
    for (ix, label) in PLACES.iter().enumerate() {
        let count = cases.iter().filter(|(case, _)| case.place as usize == ix).count();
        if let Some(place_button) = el(&format!("place-{ix}")) {
            if count > 0 {
                let _ = place_button.set_attribute("data-county-count", &count.to_string());
                let _ = place_button.set_attribute("aria-label", &format!("{label}，有 {count} 件来报"));
            } else {
                let _ = place_button.remove_attribute("data-county-count");
                let _ = place_button.remove_attribute("aria-label");
            }
        }
    }
}

fn due_text(due: u32) -> String {
    if due % 24 == 0 { format!("第 {} 日夜前", due / 24) }
    else { format!("第 {} 日 {:02}:00 前", due / 24 + 1, due % 24) }
}

fn dialog(method: &str) {
    let Some(panel) = el("county-case") else { return; };
    if method == "showModal" && panel.has_attribute("open") { return; }
    if method == "close" && !panel.has_attribute("open") { return; }
    let target = JsValue::from(panel);
    if let Ok(value) = js_sys::Reflect::get(&target, &JsValue::from_str(method)) {
        if let Ok(action) = value.dyn_into::<js_sys::Function>() { let _ = action.call0(&target); }
    }
}

pub fn close() { dialog("close"); }

pub fn is_open() -> bool { el("county-case").is_some_and(|panel| panel.has_attribute("open")) }

pub fn scene(story: &Story, case: &Case, city: &City, watch: &Watch) {
    let Status::Open { due } = story.state(case) else { return; };
    let seen = story.examined(case);
    let plate = folio::case(case.id, case.exhibit);
    let person = cast::find(case.actor);
    let actor = if case.actor == "船娘" { "许三娘" } else { case.actor };
    let mut html = format!(
        "<header class=\"county-heading\"><div><p>{} <span>{}</span></p><h2 id=\"county-title\">{}</h2></div><button type=\"button\" class=\"county-close\" data-act=\"county-close\" autofocus aria-label=\"返回汛簿\">×</button></header>",
        PLACES[case.place as usize], due_text(due), case.title,
    );
    let _ = write!(html, "<div class=\"county-scene\">{}<div class=\"county-person\">{}</div><blockquote><cite>{actor} <small>{}</small></cite><p>“{}”</p></blockquote></div><div class=\"county-readings\">{}</div>",
        folio::picture(plate), cast::bust(person), person.role, case.line, folio::situation(plate, city));
    if case.id == 1 {
        let hint = if seen {
            "桩印已经看清。选一条批示前，先比交给谁、多久回报，有没有占着同一班人。"
        } else {
            "先点图上的断桩，或下方「照一照两圈桩印」。把旧堤脚与眼下的回水线对照，再下批示。"
        };
        let _ = write!(html, "<p class=\"guide-inset\">{hint}</p>");
        html.push_str("<div class=\"stake-diagram stake-plate\" aria-label=\"堤脚近景，老杜指着两截断木和一根系着绳的桩\"><span class=\"old-bank\">旧堤脚</span><button type=\"button\" data-act=\"county-inspect\" data-i=\"1\" aria-label=\"照看第一个断桩\"></button><button type=\"button\" data-act=\"county-inspect\" data-i=\"1\" aria-label=\"照看第二个断桩\"></button><button type=\"button\" data-act=\"county-inspect\" data-i=\"1\" aria-label=\"照看系绳的标桩\"></button><span class=\"new-edge\">回水已越线</span></div>");
    }
    if case.id == 4 {
        html.push_str("<div class=\"county-flow\" aria-label=\"按1841年奏档绘制的水路先后示意\"><strong>三十一堡</strong><div class=\"county-flow-old\"><time>8月2日</time><i aria-hidden=\"true\"></i><span>局部漫堤<br>主流仍在故道</span></div><div class=\"county-flow-new\"><time>8月8日</time><i aria-hidden=\"true\"></i><span>大溜入东北大沟<br>下游旧河断流</span></div></div>");
    }
    html.push_str("<div class=\"county-evidence\">");
    if seen {
        let _ = write!(html, "<p class=\"county-finding\"><strong>{}</strong>{}</p>", case.exhibit, case.finding);
    } else {
        let _ = write!(html, "<button type=\"button\" id=\"county-inspect\" data-act=\"county-inspect\" data-i=\"{}\">{} <span>查看现场</span></button>", case.id, case.exhibit);
    }
    if !case.map.is_empty() {
        let topic = if case.map == "xiangfu" { "opening" } else { case.map };
        let (image, name) = match topic {
            "names" => ("county.webp", "三十一堡与黄河故道"),
            "floodtrace" => ("county.webp", "三十一堡来水前后"),
            "supply" => ("county.webp", "朱仙镇粮路"),
            "westwall" => ("county.webp", "西北城角来水"),
            "westlow" => ("county.webp", "城西、接应路与低地"),
            _ => ("xiangfu.webp", "师爷案上的祥符图"),
        };
        let _ = write!(html, "<button type=\"button\" class=\"county-map\" data-atlas-open=\"{topic}\" aria-haspopup=\"dialog\"><img src=\"./assets/atlas/{image}\" alt=\"\"><span>{name}<small>展开舆图 ↗</small></span></button>");
    }
    html.push_str("</div>");

    let mut context = Vec::new();
    if case.id == 2 && story.surveyed { context.push("老杜已经带回东堤实勘线。"); }
    if matches!(case.id, 6 | 9 | 19 | 21 | 22 | 31) && story.route { context.push("已验过的回航线可供这趟用。"); }
    if matches!(case.id, 6 | 9 | 19 | 21 | 22 | 31) && !story.route { context.push("返航待核，渡船当前多留一小时。"); }
    if case.id == 17 { context.push(if story.registered { "赈册已补借居地，本次可直接查访。" } else { "借居地还不全，查访多耗一小时。" }); }
    if matches!(case.id, 11 | 21 | 25 | 30) && story.arrears() { context.push("已有一笔欠款挂账，协守或临拨不冲销旧欠。"); }
    if !context.is_empty() { let _ = write!(html, "<p class=\"county-context\">{}</p>", context.join("　")); }

    html.push_str("<div class=\"county-orders\" aria-label=\"现场批示\">");
    for (index, order) in case.options.iter().enumerate() {
        let lack = story.lack(case, index, city, watch);
        let mut costs = format!("{} · {}小时", order.lane.word(), story.duration(case, order));
        let silver = story.silver(case, order);
        if silver > 0 { let _ = write!(costs, " · 银{silver}两"); }
        if order.grain > 0 { let _ = write!(costs, " · 粮{}石", order.grain); }
        if order.crew > 0 { let _ = write!(costs, " · 夫{}", order.crew); }
        if case.id == 5 && index == 0 { costs.push_str(" · 秸料1垛"); }
        let _ = write!(html, "<button type=\"button\" data-act=\"county-choose\" data-id=\"{}\" data-i=\"{index}\"{}><strong>{}</strong><small>{}</small>{}</button>",
            case.id, if lack.is_some() { " disabled" } else { "" }, order.label, costs,
            lack.map_or_else(String::new, |reason| format!("<em>{reason}</em>")),
        );
    }
    let _ = write!(html, "</div>{}", citation_html(case));
    set_html("county-case", &html);
    dialog("showModal");
    if seen {
        if let Some(button) = el("county-case").and_then(|d| d.query_selector(".county-orders button:not([disabled])").ok().flatten()) {
            if let Ok(control) = button.dyn_into::<web_sys::HtmlElement>() { let _ = control.focus(); }
        }
    }
}

pub fn book(story: &Story, receipts: &[folio::Receipt], focus: Option<usize>) {
    let mut html = String::from("<header class=\"county-heading\"><div><p>签押房</p><h2 id=\"county-title\">县务回执</h2></div><button type=\"button\" class=\"county-close\" data-act=\"county-close\" autofocus aria-label=\"返回汛簿\">×</button></header>");
    if !receipts.is_empty() {
        html.push_str("<div class=\"folio-receipts\" aria-label=\"批示与急报\">");
        let mut ordered = receipts.iter().enumerate().collect::<Vec<_>>();
        ordered.sort_by_key(|(index, item)| (std::cmp::Reverse(item.time), std::cmp::Reverse(*index)));
        for (index, item) in ordered {
            let evidence = item.case_id.and_then(story::find).map_or_else(String::new, |case| book_evidence(case, story));
            html.push_str(&folio::receipt(item, focus == Some(index), index, &evidence));
        }
        html.push_str("</div>");
    }
    html.push_str("<ul class=\"county-book\">");
    let mut count = 0;
    for case in CASES.iter().rev() {
        if receipts.iter().any(|entry| entry.case_id == Some(case.id)) { continue; }
        let (status, note) = match story.state(case) {
            Status::Missed => ("逾期", case.missed),
            Status::Working(i) => ("在办", case.options[i].label),
            _ => continue,
        };
        count += 1;
        let _ = write!(html, "<li><details class=\"folio-receipt\"><summary><strong>{}</strong><em>{status}</em></summary><section>{}<p>{note}</p>",
            case.title, folio::picture(folio::case(case.id, case.exhibit)));
        let _ = write!(html, "{}</section></details></li>", book_evidence(case, story));
    }
    if count == 0 && receipts.is_empty() { html.push_str("<li>已交办的案会在这里记进度，办结后可对回执。</li>"); }
    html.push_str("</ul>");
    set_html("county-case", &html);
    if let Some(panel) = el("county-case") { panel.set_scroll_top(0); }
    dialog("showModal");
}

fn book_evidence(case: &Case, story: &Story) -> String {
    let others = case.related.iter().filter_map(|id| story::find(*id))
        .filter(|c| story.state(c) != Status::Dormant).map(|c| c.title).collect::<Vec<_>>().join("、");
    let mut evidence = citation_html(case);
    if !others.is_empty() { let _ = write!(evidence, "<small>后续来报 · {others}</small>"); }
    evidence
}

fn piece(record: &archives::Record) -> String {
    let mut html = String::new();
    let _ = write!(html,
        "<blockquote class=\"cite-quote\">「{anchor}」</blockquote>\
         <dl class=\"cite-facts\">\
         <dt>年月</dt><dd>{when}</dd>\
         <dt>谁对谁</dt><dd>{actor}　对　{other}</dd>\
         <dt>当时</dt><dd>{action}</dd>\
         <dt>结果</dt><dd>{response}</dd>\
         <dt>只证到</dt><dd>{boundary}</dd>\
         <dt>出处</dt><dd>{locator} · {code}</dd></dl>",
        anchor = record.anchor, when = record.when(), actor = record.actor, other = record.other,
        action = record.action, response = record.response, boundary = record.boundary,
        locator = record.locator, code = record.code,
    );
    html
}

fn citation_html(case: &Case) -> String {
    let records = archives::cited_in(case.source.label);
    let mut html = format!(
        "<details class=\"county-citation\"><summary>史料折页 · 事件卡 E{0:02}</summary>\
         <p class=\"cite-card\">E{0:02}《{1}》的证物和批示属于游戏改编。展开史料志可核对本案取材、出处与证据边界。</p>\
         <button type=\"button\" class=\"county-archive cite-catalog\" data-archive=\"E{0:02}\">在史料志读本案</button>",
        case.id, case.title,
    );
    if !records.is_empty() {
        html.push_str("<ol class=\"cite-list\">");
        for record in &records {
            let _ = write!(html, "<li><header><b>{0}</b><span>{1}</span><em>{2}</em></header>{3}<button type=\"button\" class=\"county-archive cite-catalog\" data-archive=\"{0}\">核对 {0}</button></li>",
                record.id, record.place, record.kind, piece(record));
        }
        html.push_str("</ol>");
    }
    let _ = write!(html, "<p class=\"cite-tail\">{}</p><a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">核对原书或馆藏 ↗</a></details>",
        case.source.label, case.source.url);
    html
}

