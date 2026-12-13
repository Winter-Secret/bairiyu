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
    cases.sort_by_key(|(case, due)| {
        let hours = due.saturating_sub(watch.time);
        (hours > 8, folio::case_severity(case.id, hours), case.place != place, *due)
    });
    let mut html = String::new();
    for (case, due) in &cases {
        let hours = due.saturating_sub(watch.time);
        let severity = folio::case_severity(case.id, hours);
        let stamp = severity.stamp();
        let deadline = if hours <= 8 { format!("限 {hours} 小时") } else { due_text(*due) };
        let actor = if case.actor == "船娘" { "许三娘" } else { case.actor };
        let _ = write!(html,
            "<button type=\"button\" id=\"county-lead-{0}\" class=\"county-lead{1}\" data-act=\"county-open\" data-i=\"{0}\" aria-haspopup=\"dialog\">{stamp}<span>{2} · {3}</span><strong>{4}</strong><small>{5}</small></button>",
            case.id, if severity == folio::Severity::Urgent { " urgent" } else { "" }, PLACES[case.place as usize], actor, case.title, deadline,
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

fn response_focus(id: usize) -> Option<[(&'static str, &'static str); 2]> {
    Some(match id {
        3 => [("待接的人", "南门外还有人走在低路上"), ("水到哪里", "门前已过第一道水签")],
        5 => [("待撤的人", "墙背住户要走小路过交叉口"), ("来水所向", "洪流直冲西北城墙脚")],
        6 => [("料在何处", "整石还在船上"), ("靠岸险处", "原卸点看不清，需改到高岸卸料")],
        20 => [("待接的人", "两份名单要共用一条船"), ("接应地点", "一队已找到去处，一队仍需床位")],
        21 => [("待接的人", "埠上有人还按旧船牌等候"), ("可用的船", "一条救急船排了两班活")],
        _ => return None,
    })
}

pub fn scene(story: &Story, case: &Case, city: &City, watch: &Watch) {
    let Status::Open { due } = story.state(case) else { return; };
    let seen = story.examined(case);
    let first_inspection = case.id == 1 && !seen;
    let plate = folio::case(case.id, case.exhibit);
    let person = cast::find(case.actor);
    let actor = if case.actor == "船娘" { "许三娘" } else { case.actor };
    let focus = response_focus(case.id);
    let repair_estimate = case.id == 2;
    let actor_role = if repair_estimate { "经手河工文书" } else { person.role };
    let urgent_wall = case.id == 5;
    let wages = case.id == 30;
    let style = folio::CardStyle::county(case.id);
    let routine = style == folio::CardStyle::Voices;
    let hours = due.saturating_sub(watch.time);
    let stamp = folio::case_severity(case.id, hours).stamp();
    let clock = if hours <= 8 { format!("限 {hours} 小时 · {}", due_text(due)) } else { due_text(due) };
    if let Some(panel) = el("county-case") {
        let _ = panel.set_attribute("data-rhythm", style.rhythm());
        let _ = panel.toggle_attribute_with_force("data-first-inspection", first_inspection);
    }
    let mut html = format!(
        "<header class=\"county-heading\"><div><p class=\"case-heading-meta\">{stamp}<span>{}</span><span class=\"county-deadline{}\">{clock}</span></p><h2 id=\"county-title\">{}</h2>\
         <p class=\"story-format\"><strong>{}</strong><span>{}</span></p>\
         <button type=\"button\" class=\"gloss-link\" data-story-map=\"E{:02}\" aria-haspopup=\"dialog\">前后剧情</button>\
         <button type=\"button\" class=\"gloss-link glossary-launch\" data-gloss-case=\"E{:02}\" data-gloss-launch aria-haspopup=\"dialog\" hidden>查词</button>\
         </div><button type=\"button\" class=\"county-close\" data-act=\"county-close\" autofocus aria-label=\"返回汛簿\">×</button></header>",
        PLACES[case.place as usize], if hours <= 8 { " is-close" } else { "" }, case.title, style.label(), style.cue(), case.id, case.id,
    );
    let (scene_class, artwork) = if matches!(style, folio::CardStyle::Papers | folio::CardStyle::Voices) || case.id == 1 {
        ("county-scene county-scene-brief", String::new())
    } else if focus.is_some() {
        ("county-scene county-scene-wall", folio::picture(plate))
    } else {
        ("county-scene", folio::picture(plate))
    };
    let readings = if first_inspection || wages {
        String::new()
    } else if case.id == 1 {
        folio::situation_on_bank(plate, city, Some(2))
    } else if urgent_wall {
        folio::situation_on_bank(plate, city, Some(0))
    } else {
        folio::situation(plate, city)
    };
    html.push_str("<div class=\"county-spread\">");
    if let Some(thread) = crate::story::threads::case(case.id) {
        let _ = write!(html, "<p class=\"story-thread-label\">{}</p>", thread.name());
    }
    let trail = story::threads::case_trail(case.id, story);
    if let Some(trail) = trail {
        html.push_str(&folio::story_trail(trail));
    } else {
        let previous = story::threads::case_context(case.id, story);
        html.push_str(&folio::scene_sequence(case.notice, previous.as_deref(), crate::scene_briefs::county_decision(case.id)));
    }
    if let Some(items) = focus {
        html.push_str("<dl class=\"county-response-focus\">");
        for (label, fact) in items {
            let _ = write!(html, "<div><dt>{label}</dt><dd>{fact}</dd></div>");
        }
        html.push_str("</dl>");
    }
    html.push_str("<div class=\"county-report\">");
    if wages {
        html.push_str(r#"<figure class="wage-exhibits">
          <figcaption>案上两联 <small>剧情道具</small></figcaption>
          <div class="wage-pair">
            <div class="wage-slip">
              <b>领款回文</b>
              <dl><div><dt>款目</dt><dd>河工旧价</dd></div><div><dt>上级回文</dt><dd>准支</dd></div></dl>
              <span class="wage-seal" aria-hidden="true">县<br>库</span>
            </div>
            <div class="wage-slip wage-receipt">
              <b>收讫底联</b>
              <dl><div><dt>款目</dt><dd>河工旧价</dd></div><div><dt>领人画押</dt><dd class="wage-blank" aria-label="空白">　</dd></div></dl>
            </div>
          </div>
        </figure>"#);
    }
    if routine {
        let _ = write!(html, "<div class=\"county-note-strip\">{}", folio::picture(plate));
    }
    let _ = write!(html, "<div class=\"{scene_class}\">{artwork}<details class=\"county-person\"><summary aria-label=\"查看{actor}的人物小传\">{}</summary><p><strong>{actor}</strong> · {}<br>{}</p></details><blockquote><cite>{actor} <small>{}</small></cite><p>“{}”</p></blockquote></div>",
        cast::bust(person), actor_role, person.stance, actor_role, case.line);
    if routine { html.push_str("</div>"); }
    if !routine && !readings.is_empty() {
        let _ = write!(html, "<div class=\"county-readings\">{readings}</div>");
    }
    if case.id == 1 {
        html.push_str(r#"<figure class="stake-plate"><img src="./assets/art/broken-stakes.webp" alt="堤脚边，两截短桩断在回水里，右边高桩系着麻绳。">
            <button type="button" style="--stake-x:37%;--stake-y:50%" data-act="county-inspect" data-i="1" aria-label="照看左侧断桩"></button>
            <button type="button" style="--stake-x:49%;--stake-y:48%" data-act="county-inspect" data-i="1" aria-label="照看中间断桩"></button>
            <button type="button" style="--stake-x:60%;--stake-y:46%" data-act="county-inspect" data-i="1" aria-label="照看系绳的标桩"></button>
            <figcaption>水边两处断口 · 右边的桩还挂着标记旧岸沿的绳</figcaption></figure>"#);
    }
    if first_inspection {
        html.push_str("<button type=\"button\" id=\"county-inspect\" class=\"stake-inspect\" data-act=\"county-inspect\" data-i=\"1\">对照断桩与旧绳</button>");
        html.push_str(&citation_html(case));
        html.push_str("</div></div>");
        set_html("county-case", &html);
        dialog("showModal");
        if let Some(control) = el("county-inspect").and_then(|button| button.dyn_into::<web_sys::HtmlElement>().ok()) {
            let _ = control.focus();
        }
        return;
    }
    html.push_str("</div><div class=\"county-ruling\"><div class=\"county-evidence\">");
    if seen {
        let _ = write!(html, "<p class=\"county-finding\"><strong>{}</strong>{}</p>", case.exhibit, case.finding);
    } else {
        let prompt = if wages { "逐联核对" } else if case.id == 12 { "核对旧票与新名册" } else { "查看现场" };
        let _ = write!(html, "<button type=\"button\" id=\"county-inspect\" data-act=\"county-inspect\" data-i=\"{}\">{} <span>{prompt}</span></button>", case.id, case.exhibit);
    }
    if !case.map.is_empty() {
        let topic = if case.map == "xiangfu" { "opening" } else { case.map };
        let (name, hint) = match topic {
            "gate" => ("找南门和出城方向", "对照城门、驿道与门外接应"),
            "names" => ("找三十一堡", "对照张家湾与府城的西北方位"),
            "floodtrace" => ("对照三段来水", "查看漫堤、改向与逼城的先后"),
            "supply" => ("从朱仙镇到祥符", "驿道用于辨方位 · 到岸另验"),
            "westwall" => ("看哪段城墙受冲", "沿来水方向找到城墙西北角"),
            "westlow" => ("找西洼接应处", "对照积水低地与回城方向"),
            _ if repair_estimate => ("对照馆藏祥符河图", "辨认城与两岸。案里断桩、受冲位置和查验范围为剧情设置。"),
            _ => ("师爷案上的祥符图", "对读原图上的城符、河工与两岸"),
        };
        let preview = folio::map_thumbnail(topic);
        let _ = write!(html, "<button type=\"button\" class=\"county-map\" data-atlas-open=\"{topic}\" aria-haspopup=\"dialog\">{preview}<span>{name} ↗<small>{hint}</small></span></button>");
    }
    html.push_str("</div>");

    if let Some(items) = crate::scene_briefs::county_exhibits(case.id) {
        let label = if case.id == 12 { "旧领粥票与高地名册" } else { "本案单据和标记" };
        html.push_str(&folio::work_papers(label, items));
    }

    let mut context = Vec::new();
    if repair_estimate {
        context.push(if story.surveyed { "你和老杜已核过断桩附近的靠岸位置，眼下可用这段新记录。"
            } else { "还没有断桩旁完整的新记录。先看退回的文书，认清今天能护哪一小截。" });
    }
    if matches!(case.id, 6 | 9 | 19 | 21 | 22 | 31) && story.route { context.push("已验过的回航线可供这趟用。"); }
    if matches!(case.id, 6 | 9 | 19 | 21 | 22 | 31) && !story.route { context.push("返航待核，渡船当前多留一小时。"); }
    if case.id == 29 {
        context.push(if city.breach == 0 { "本局未发生决口。此次核对现有堤段和沿线备料。" }
            else if city.mouth >= 3 { "本局已有过决口，口门已合龙；这次核交已完和余下的河工。" }
            else { "本局仍有未合龙的口门。此案只核交，不会自动完成合龙。" });
    }
    if matches!(case.id, 11 | 21 | 25 | 30) && story.arrears() { context.push("已有一笔欠款挂账，协守或临拨不冲销旧欠。"); }
    if !context.is_empty() { let _ = write!(html, "<p class=\"county-context\">{}</p>", context.join("　")); }

    let orders_title = if focus.is_some() { "现在如何处置" } else if wages { "这笔工钱如何处理" } else if repair_estimate { "东堤今天先办哪件事" } else { "批示" };
    let _ = write!(html, "<section class=\"county-orders\" aria-labelledby=\"county-options-title\"><h3 id=\"county-options-title\">{orders_title}</h3>");
    if trail.is_some() {
        let _ = write!(html, r#"<p class="case-decision">{}</p>"#, crate::scene_briefs::county_decision(case.id));
    }
    let promised = crate::scene_briefs::county_actions(case.id);
    for (index, order) in case.options.iter().enumerate() {
        let lack = story.lack(case, index, city, watch);
        let mut costs = format!("{} · {}小时", order.lane.word(), story.duration(case, order));
        let silver = story.silver(case, order);
        if silver > 0 { let _ = write!(costs, " · 银{silver}两"); }
        if order.grain > 0 { let _ = write!(costs, " · 粮{}石", order.grain); }
        if order.crew > 0 { let _ = write!(costs, " · 夫{}", order.crew); }
        if case.id == 5 && index == 0 { costs.push_str(" · 秸料1垛"); }
        let metrics = if lack.is_none() {
            folio::decision_changes(city, &story.preview(case, index, city))
        } else {
            String::new()
        };
        let action = if story.pay_already_settled(case, order) {
            if case.id == 21 { "已查明船脚没有旧欠。核单并留急舟，县库无需再支银。" }
            else { "县案工钱册没有待兑旧欠。这次只核对原批文和收条，县库无需再支银。" }
        } else {
            promised[index]
        };
        let reason = crate::story::threads::case_choice(case.id, index)
            .map_or_else(String::new, |text| format!(r#"<span class="decision-reason">{text}</span>"#));
        let relief = crate::story::threads::shelter_or_meals(story, order)
            .map_or_else(String::new, |text| format!(r#"<span class="county-outcome-size">{text}</span>"#));
        let effect = format!(r#"<span class="county-option-effect">{action}</span>{reason}{relief}{metrics}"#);
        let _ = write!(html, "<button type=\"button\" data-act=\"county-choose\" data-id=\"{}\" data-i=\"{index}\"{}><strong>{}</strong><small>{}</small>{effect}{}</button>",
            case.id, if lack.is_some() { " disabled" } else { "" }, order.label, costs,
            lack.map_or_else(String::new, |reason| format!("<em>{reason}</em>")),
        );
    }
    html.push_str("</section>");
    if routine {
        let _ = write!(html, "<details class=\"county-scene-notes\"><summary>本局读数</summary>{readings}</details>");
    }
    let _ = write!(html, "{}</div></div>", citation_html(case));
    set_html("county-case", &html);
    dialog("showModal");
    if seen {
        if let Some(button) = el("county-case").and_then(|d| d.query_selector(".county-orders button:not([disabled])").ok().flatten()) {
            if let Ok(control) = button.dyn_into::<web_sys::HtmlElement>() { let _ = control.focus(); }
        }
    }
}

pub fn book(story: &Story, receipts: &[folio::Receipt], focus: Option<usize>) {
    if let Some(panel) = el("county-case") {
        let _ = panel.remove_attribute("data-rhythm");
    }
    let mut html = String::from("<header class=\"county-heading\"><div><p>签押房</p><h2 id=\"county-title\">县务回执</h2></div><button type=\"button\" class=\"county-close\" data-act=\"county-close\" autofocus aria-label=\"返回汛簿\">×</button></header>");
    if !receipts.is_empty() {
        html.push_str("<div class=\"folio-receipts\" aria-label=\"批示与急报\">");
        let mut ordered = receipts.iter().enumerate().collect::<Vec<_>>();
        ordered.sort_by_key(|(index, item)| (focus != Some(*index), std::cmp::Reverse(item.time), std::cmp::Reverse(*index)));
        for (index, item) in ordered {
            let evidence = if let Some(case) = item.case_id.and_then(story::find) {
                book_evidence(case, story)
            } else if let Some(case) = crate::neighbor_cases::filed(item.title) {
                let mut links = String::from("<details class=\"county-citation\"><summary>邻县案的史料与改编</summary>");
                for id in case.evidence {
                    let _ = write!(links, "<button type=\"button\" class=\"county-archive cite-catalog\" data-archive=\"{id}\">核对 {id}</button>");
                }
                links.push_str("</details>");
                links
            } else { String::new() };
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
        "<details class=\"county-citation\"><summary>本案取材与改编</summary>\
         <p class=\"cite-card\">E{0:02}《{1}》的证物和批示属于游戏改编。事件卡会列出本案所参照的史料及其证据边界。</p>\
         <button type=\"button\" class=\"county-archive cite-catalog\" data-archive=\"E{0:02}\">读游戏事件卡 · E{0:02}</button>",
        case.id, case.title,
    );
    for id in case.source.label.split(|c: char| !c.is_ascii_alphanumeric()) {
        if matches!(id, "H02" | "H03" | "H04" | "H05" | "H06" | "R013") {
            let _ = write!(html, r#"<button type="button" class="county-archive cite-catalog" data-archive="{id}">查看影印 · {id}</button>"#);
        }
    }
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

