//! Links from reports to the handbook. Recorded causes travel with the report.

use crate::game::Msg;

pub fn title_node(title: &str) -> Option<&'static str> {
    Some(match title {
        "商税短收" | "夜间收支" => "tax",
        "病坊人多" | "病坊积压" | "病坊延误" | "施药问疾" => "clinic",
        "病坊急报" | "疫势及市" | "疫病" => "plague",
        "病坊拖累点役" | "河工缩班" | "村里留人顾田" => "labor",
        "征夫护堤" => "conscript",
        "粮价预警" | "市粮断供" | "粮行搭船米到铺" | "开仓平粜" => "stock",
        "米价转涨" | "粮行迟开" => "price",
        "米行聚众" => "crowd",
        "仓粮告罄" => "rations",
        "邻境购粮" => "grain",
        "决口冲损仓粮" | "河堤决口" => "breach",
        "塘报递到" | "购塘报" => "report",
        "洪峰抵城" => "crest",
        "水逼堤顶" => "margin",
        "堤下异响" => "seep",
        "巡堤查险" => "patrol",
        "加筑堤埽" => "height",
        "开渠分洪" | "束水攻沙" => "diversion",
        "挂缆合龙" | "填漏压实" => "mouth",
        "南门备船" | "南门抢险" | "转砖近埠" => "gate",
        "迁民高阜" => "shelter",
        "邻境灾户到城" | "住户连夜离城" => "population",
        "煮粥赈饥" | "粥棚怨言" => "porridge",
        "赴邻埠买秸料" => "bundles",
        "粮行罢市" | "粮行遭抢" | "堤工抗役" | "两方联呈" | "联呈限期"
        | "同盟如期待复" | "同盟散去" | "劳役联呈回批" => "coalition",
        "约定失期" => "accord",
        "五方势倾" | "门里门外" | "粜与籴" | "堤上的欠条" => "tilt",
        "一方离心" => "factions",
        "五方通融" | "人情债" => "favor",
        "劝分富户" => "levy",
        "邻封来函" | "邻封逾期" | "邻县夜间往来" => "neighbors",
        "报灾请赈" => "relief",
        "输粟助漕" => "tribute",
        "御史亲见决口" | "御史返京" | "御史巡河" => "audit",
        _ => return None,
    })
}

pub fn report_node(report: &Msg) -> Option<(&'static str, &'static str)> {
    report.bulletin.map(|(_, title)| title).into_iter()
        .chain(report.posting.map(|posting| posting.title))
        .find_map(|title| title_node(title).map(|node| (node, title)))
}

pub fn forecast_node(key: &str) -> Option<&'static str> {
    Some(match key {
        k if k.starts_with("bank-") => "margin",
        k if k.starts_with("case-") => "case",
        k if k.starts_with("neighbor-") => "neighbors",
        k if k.starts_with("accord-") => "accord",
        "mouth" => "mouth",
        "river-strategy" => "diversion",
        "opportunity-report" => "report",
        "tax-forecast" => "tax",
        "river-observed" => "seep",
        "grain" | "opening-grain" => "grain",
        "opening-reserve" => "reserve",
        "market" => "stock",
        "market-price" => "price",
        "relief-budget" | "cash" => "silver",
        "clinic" => "clinic",
        "shelter-observed" | "opening-shelter" => "shelter",
        "shelter-food" => "porridge",
        "ultimatum" | "coalition" | "labor-repair" => "coalition",
        "gate" => "gate",
        "court" => "court",
        "audit" => "audit",
        "morale" => "morale",
        "population" => "population",
        "bundles" => "bundles",
        "power" => "tilt",
        "river-crew-trust" | "merchant-trust" | "opening-council" => "factions",
        "crew" => "labor",
        _ => return None,
    })
}

pub fn time_label(time: u32, nightly: bool) -> String {
    if nightly && time % 24 == 0 {
        format!("第 {} 日夜结", time / 24)
    } else {
        format!("第 {} 日 {:02}:00", time / 24 + 1, time % 24)
    }
}

pub fn escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn context(node: &str, title: &str, note: &str, when: &str, kind: &str) -> String {
    format!(
        r#"data-mechanism-open="{node}" data-mechanism-title="{}" data-mechanism-evidence="{}" data-mechanism-when="{}" data-mechanism-kind="{kind}""#,
        escape(title), escape(note), escape(when),
    )
}

pub fn report_link(node: &str, title: &str, note: &str, time: u32, nightly: bool, label: &str) -> String {
    format!(r#"<button type="button" class="mechanism-report-link" aria-haspopup="dialog" {}>{}</button>"#,
        context(node, title, note, &time_label(time, nightly), "actual"), escape(label))
}
