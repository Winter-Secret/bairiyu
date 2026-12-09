//! 界面：把状态写进 index.html 的各个区块。

use crate::accord::{Accords, SIDES};
use crate::events::{self, EventDef};
use crate::magistrate::{Desk, Task};
use crate::cast::Persona;
use crate::neighbors;
use crate::gate::{self, Operation, Trip};
use crate::story::{self, Status, Story};
use crate::watch::{self, Lane, Watch, Work};
use crate::game::{fmt_n, fmt_wan, City, CrestOutlook, Ending, Kind, Msg, OrderDef, DIKE_CAP, ORDERS, SEC_NAMES, DAYS};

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

pub fn set_place(id: u8) {
    for i in 0..3u8 {
        if let Some(b) = el(&format!("place-{}", i)) {
            let _ = b.set_attribute("aria-pressed", if i == id { "true" } else { "false" });
        }
    }
    // 河势图只在堤上可用；衙内、市井让出画面给各自的光景。
    show("river-board", id == 0);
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

fn pct(v: f64) -> i64 {
    v.round().clamp(0.0, 100.0) as i64
}

pub fn render(
    city: &City, watch: &Watch, log: &[(u32, Msg)], phase_plan: bool, place: u8,
    draft: Option<Draft>, running: bool, accords: &Accords, council: Option<usize>,
    neighbors_open: bool,
) {
    render_watch(city, watch, phase_plan, draft.is_some() || council.is_some() || neighbors_open, running);
    disable("council-launch", !phase_plan);
    if let Some(launch) = el("council-launch") {
        let angry = city.angry();
        let overdue = accords.active.iter().flatten().any(|promise| promise.due <= city.day);
        let notice = if angry.value < 26.0 { format!("{}已不愿合作", angry.name) }
            else if overdue { "今日有约到期".into() } else { "查看各方约定".into() };
        let _ = launch.set_attribute("title", &notice);
        let _ = launch.set_attribute("data-concern", if angry.value < 26.0 || overdue { "true" } else { "false" });
    }
    let letters = city.neighbors.pending();
    let label = if letters > 0 { format!("邻县 {letters}") } else { "邻县".to_string() };
    set_text("neighbors-launch", &label);
    if let Some(launch) = el("neighbors-launch") {
        let tip = if letters > 0 {
            format!("{letters} 封邻县来信等着回覆；三日不回，就当辞了")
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
    set_text("courtv", &format!("{:.0}", city.court));
    set_text("courttag", if city.court < 15.0 {
        "弹章将至"
    } else if city.court < 30.0 {
        "部文催办"
    } else if city.court < 45.0 {
        "奏疏难达"
    } else if city.court >= 76.0 {
        "京中注目"
    } else if city.court >= 65.0 {
        "部议从优"
    } else {
        "可递奏疏"
    });
    if let Some(e) = el("court") {
        let cl = e.class_list();
        let _ = if city.court < 45.0 { cl.add_1("low") } else { cl.remove_1("low") };
    }
    set_html("track", &format!("<i style=\"width:{}%\"></i>", (city.day as f64 / DAYS as f64 * 100.0).min(100.0)));

    // 汛情：水位与四段堤
    set_text("pcr-sub", season(city.day));
    let dike_at = (city.dike / 10.8 * 100.0).min(100.0);
    let water_at = (city.water / 10.8 * 100.0).min(100.0);
    let margin = city.bank_clearance(city.critical_bank());
    if let Some(ui) = el("ui") {
        let cl = ui.class_list();
        let _ = if margin < 0.6 { cl.add_1("flood-close") } else { cl.remove_1("flood-close") };
    }
    let danger = if margin < 0.5 {
        "hot"
    } else if margin < 1.2 {
        "warm"
    } else {
        ""
    };
    let mut g = String::new();
    g.push_str(&crest_card_html(city));
    g.push_str(&format!(
        "<div class=\"g {}\"><div class=\"gl\"><span>水位</span><b>{:.2} 丈</b></div>\
         <div class=\"bar\"><i style=\"width:{}%\"></i><u style=\"left:{}%\"></u></div></div>",
        if danger.is_empty() { "ok" } else { "bad" },
        city.water,
        water_at,
        dike_at
    ));
    g.push_str("<div class=\"secs\">");
    for i in 0..4 {
        let sec = &city.sections[i];
        let cls = if city.water >= sec.dike {
            "sec hot"
        } else if city.water > sec.dike - 0.35 || sec.wet > 78.0 {
            "sec warm"
        } else {
            "sec"
        };
        let (mark, mcls) = if city.water >= sec.dike {
            ("漫".to_string(), "hz hot")
        } else if sec.wet > 78.0 {
            ("渗".to_string(), "hz warn")
        } else {
            (format!("{:.0}", sec.wet), "hz")
        };
        g.push_str(&format!(
            "<div class=\"{}\"><span class=\"sn\">{}</span><span class=\"sh\">{:.2}</span>\
             <div class=\"sbar\"><i style=\"width:{}%\"></i></div><span class=\"{}\">{}</span></div>",
            cls,
            SEC_NAMES[i],
            sec.dike,
            pct(sec.wet),
            mcls,
            mark
        ));
    }
    g.push_str("</div>");
    g.push_str(&forecast_html(city));
    set_html("gauges", &g);

    // 城中
    let grain_days = city.grain / city.daily_grain_need().max(1.0);
    let grain_cls = if grain_days < 8.0 { "low" } else { "" };
    let silver_cls = if city.silver < 500.0 { "low" } else { "" };
    let mut s = String::new();
    s.push_str("<div class=\"flabel\">备汛</div>");
    s.push_str(&stat("仓粮", &fmt_n(city.grain), "石", grain_cls, &format!(
        "每日耗粮约{}石，眼下约可支{:.0}日。少于八日之粮，民心会转坏；断粮就要出饿殍。籴粮、劝分、请赈都能补仓。",
        fmt_n(city.daily_grain_need()), grain_days
    )));
    s.push_str(&stat("库银", &fmt_n(city.silver), "两", silver_cls,
        "发差、买料、堵口都要现银。商税每日进项；民心与市面越差，税越少。"));
    s.push_str(&stat("夫役", &format!("{:.0}", city.labor), "人", "",
        "每日清晨回补。筑堤、巡堤、堵口都占人；征夫能添人，但农户会积怨。"));
    s.push_str(&stat("备秸料", &city.bundles.to_string(), "垛",
        if city.bundles < 2 { "down" } else { "" },
        "挂缆一次耗二垛，填漏压实再耗一垛。汛峰前料不凑手，口门就压不住。"));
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
        "<div class=\"market\" title=\"米价过八钱，民心每日下磨；过六钱八，民力渐紧。开仓平粜能压价，籴粮则把价再抬高。\"><span>米价</span><b>{:.2}</b><small>两/石</small><i>平粜得 {:.0} 两 · {}</i></div>",
        city.price,
        city.sell_gain(),
        price_note
    ));
    s.push_str("<div class=\"minor\"><div class=\"flabel\">城中杂事</div>");
    s.push_str(&stat("人口", &fmt_wan(city.pop), "口", "",
        "决口、疫病、饥荒都会减人。少于初时的三成半，城就空了。"));
    s.push_str(&format!(
        "<div class=\"stat\" title=\"{}\"><span>方略</span><b>{}</b></div>",
        city.strategy_note(),
        city.strategy_name()
    ));
    s.push_str(&format!(
        "<div class=\"flabel\">民情</div><div class=\"facs\">{}</div>",
        city.factions
            .iter()
            .enumerate()
            .map(|(index, f)| {
                let cls = if f.value < 26.0 {
                    "fac low"
                } else if f.value < 38.0 {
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
    if let Some(text) = city.ultimatum_text() {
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
    // 一方太盛、一方太弱，不必等你得罪谁，他们自己就会生事。
    // 城栏只报真会找上门的那一对；这一对已经了结、城中却仍失衡时，只提醒人心在损。
    if let Some((top, low, _)) = city.power_pair() {
        s.push_str(&format!(
            "<div class=\"ultimatum closed\"><b>势倾</b><span>{}势盛（{:.0}），{}受压（{:.0}）。人心被两边拉扯着日损，再没人管，迟早生事。</span></div>",
            city.factions[top].name, city.factions[top].value, city.factions[low].name, city.factions[low].value
        ));
    } else {
        let (top, low, spread) = city.power_rank();
        if spread >= 24.0 {
            s.push_str(&format!(
                "<div class=\"ultimatum closed\"><b>势倾</b><span>{}势盛（{:.0}），{}受压（{:.0}）。人心被两边拉扯着日损。</span></div>",
                city.factions[top].name, city.factions[top].value, city.factions[low].name, city.factions[low].value
            ));
        }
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
    s.push_str(&stat("疫势", &format!("{:.0}", city.plague), "", if city.plague >= 48.0 { "down" } else { "" },
        "过四十八开始病死；过五十商税减少；过六十民心日损。施药、掩骼、分棚错队能压。"));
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
    set_text("pst-sub", &format!("户口 {}", cn_wan(city.pop)));

    if let Some(side) = council {
        render_council(city, accords, side);
    } else if neighbors_open {
        render_neighbors(city, watch);
    } else {
        render_order_book(city, watch, phase_plan, place, draft);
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
        l.push_str(&format!(r#"<div class="li {}"><span class="d">{}日 {:02}时</span>{}</div>"#, cls, filed / 24 + 1, filed % 24, m.text));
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
        0 => "选一段去看堤脚。查到渗痕才能就地抢护。",
        1 => "核清今夜的口粮，再决定要不要往高仓留一批粮。",
        _ => "亲自问棚户，核清谁还领不到粮、哪里排不开队。",
    };
    let text = if let Some(job) = active {
        let where_to = job.place().unwrap_or("");
        format!("{}{} · 预计 {:02}:00 办完，差事同时推进。", where_to, job.name(), job.due % 24)
    } else if let Some((time, message)) = note {
        format!("{}日 {:02}:00 · {}", time / 24 + 1, time % 24, message)
    } else { lead.to_string() };
    set_text("personal-note", &text);

    let action = |task: Task, id: &str, label: &str, cost: &str| {
        let lack = pause_notice.or_else(|| {
            if active.is_some() { Some("知县尚在办事") } else { desk.unavailable(task, city) }
        });
        let detail = lack.unwrap_or(cost);
        format!(
            r#"<button type="button" class="personal-action" data-act="personal" data-id="{}" data-i="{}"{}><span>{}</span><small>{}</small></button>"#,
            id, task.bank().unwrap_or(0),
            if lack.is_some() { " disabled" } else { "" },
            label, detail
        )
    };

    let mut actions = String::new();
    match place {
        0 => {
            for (i, bank) in SEC_NAMES.iter().enumerate() {
                if desk.surveyed[i] == city.day && desk.unavailable(Task::Brace(i), city).is_none() {
                    actions.push_str(&action(Task::Brace(i), "brace", &format!("护{}", bank), "2小时 · 银45 · 夫6"));
                } else {
                    actions.push_str(&action(Task::Survey(i), "survey", &format!("勘{}", bank), "1小时"));
                }
            }
        }
        1 => {
            actions.push_str(&action(Task::CountGrain, "count", "清点仓粮", "1小时"));
            actions.push_str(&action(Task::StoreGrain, "store", "转运至高仓", "2小时 · 粮300 · 夫6"));
            actions.push_str(&action(Task::OpenReserve, "release", "取回高仓粮", &format!("1小时 · 存有{:.0}石", desk.reserve)));
        }
        _ => {
            actions.push_str(&action(Task::VisitShelter, "visit", "走访粥棚", "1小时"));
            actions.push_str(&action(Task::ServePorridge, "porridge", "添一锅急粥", "1小时 · 粮220 · 夫5"));
            actions.push_str(&action(Task::SplitQueue, "queue", "分棚错队", "2小时 · 夫8"));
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
        let (text, left, pct, contrast) = match active {
            Some(j) => (j.place().filter(|p| !j.name().contains(p)).map_or_else(||j.name().into(),|p|format!("{} · {}",p,j.name())), format!("还要{}小时", j.due.saturating_sub(watch.time)), j.progress(watch.time) * 100.0, "working"),
            None => ("候命".into(), String::new(), 0.0, ""),
        };
        jobs.push_str(&format!(r#"<div class="work {} {}"><i style="width:{:.0}%"></i><small>{}</small><b>{}</b><span>{}</span></div>"#,
            lane.css(), contrast, pct, lane.word(), text, left));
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
        let _=board.set_attribute("data-closure",if city.breach>0 {"open"}else{"none"});
        let dl = (city.water + 0.4 - city.dike).clamp(0.0, 0.80) / 0.80;
        let _ = board.set_attribute("data-light", if hour < 5 || hour > 18 { "night" } else { "day" });
        let p=watch.active(Lane::Boat).map_or(0.0,|j|j.progress(watch.time));
        let _=board.set_attribute("style",&format!("--crest:{:.2};--boat-on:{}",dl, if watch.busy(Lane::Boat){1}else{0}));
        if let Some(dot)=el("river-boat") {
            let x=44.0+315.0*p; let y=83.0+11.0*(p*5.5-0.6).sin();
            let _=dot.set_attribute("style",&format!("transform:translate({:.1}px,{:.1}px)",x,y));
        }
    }
    for (i, sec) in city.sections.iter().enumerate() {
        let id = format!("bank-{}",i);
        if let Some(btn) = el(&id) {
            let difficult = city.bank_clearance(i) <= 0.55 || sec.wet > 75.0;
            let working = watch.active(Lane::Dike).and_then(|job| job.target()) == Some(i);
            let _ = btn.set_attribute("data-state", if working { "working" } else if difficult { "warning" } else { "quiet" });
            let _ = btn.set_attribute("aria-label", &format!("查看{}并拟批加筑，当前{}",SEC_NAMES[i], if working {"在筑"} else if difficult {"险"} else {"暂稳"}));
            set_text(&format!("bank-mark-{}",i),if working {"工"}else if difficult {"险"}else{""});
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
pub struct Draft {
    pub order: &'static OrderDef,
    pub bank: Option<usize>,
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

fn arrival(watch: &Watch, due: u32) -> String {
    let day = if due / 24 > watch.time / 24 { "明日 " } else { "" };
    format!("{}{:02}:00 回报", day, due % 24)
}

pub fn field_guide(city: &City, watch: &Watch, story: &Story, visible: bool, place: u8, read_first: bool, gate_ready: bool) {
    let first_case = story::find(1).map(|case| story.state(case));
    let first_letter = city.neighbors.list.iter().filter(|n| n.times == 1)
        .filter_map(|n| n.ask.map(|ask| (n.name, ask.due))).min_by_key(|(_, due)| *due);
    let open_breach = city.breach > 0 && city.mouth < 3;
    let mut cue = String::new();
    if !visible {
        show("field-guide", false);
        return;
    }
    if open_breach && city.river_decided && place != 0 {
        cue = "<h3>口门待修</h3><p>去堤上看堵口进行到哪一步，以及河工、秸料还缺什么。</p>\
            <button type=\"button\" data-act=\"scene\" data-i=\"0\">查看堵口工序</button>".into();
    } else if city.day == 12 && !gate_ready && place != 0
        && watch.hour() + gate::PREP_HOURS <= gate::OPEN && !watch.busy(Lane::Dike) {
        cue = "<h3>南门天黑前要备砖</h3><p>去堤上看能否把砖先送到近埠。提前搬好，傍晚船程就能少一小时。</p>\
            <button type=\"button\" data-act=\"scene\" data-i=\"0\">去看南门备砖</button>".into();
    } else if !open_breach && !read_first {
        cue = match first_case {
            Some(Status::Open { .. }) => "<h3>老杜等你看东堤</h3><p>打开来报，先看老杜指的桩和旧水线，再决定差谁去办。</p>\
                <button type=\"button\" data-act=\"county-open\" data-i=\"1\">接老杜的来报</button>".into(),
            Some(Status::Working(_)) => "<h3>第一件县案已交办</h3><p>衙门时牌上可看当差人和回报时辰。等回报时，也可找另一班人办事。</p>\
                <button type=\"button\" data-act=\"end\">候至有事</button>".into(),
            Some(Status::Done(_)) => "<h3>东堤有回执了</h3><p>核对最初的批示、实际回报和耗用的工料。</p>\
                <button type=\"button\" data-act=\"county-book\" data-id=\"first-case\">核对第一份回执</button>".into(),
            _ => String::new(),
        };
    }
    if cue.is_empty() && !open_breach {
        cue = if let Some((name, due)) = first_letter {
            format!("<h3>{name}来信</h3><p>第 {} 日夜前回覆。翻开邻县簿，先算全应和半应各要占多少人手。</p>\
                <button type=\"button\" data-act=\"neighbors\">去看邻县来信</button>", due.saturating_sub(1))
        } else if city.plague >= 30.0 {
            "<h3>棚户里开始传病</h3><p>衙门可调人施药。若差房被占，知县也能在市井亲自分棚错队。</p>\
                <button type=\"button\" data-act=\"guide-order\" data-id=\"medicine\" data-i=\"2\">查看施药的代价</button>\
                <button type=\"button\" data-act=\"guide-personal\" data-id=\"queue\" data-i=\"2\">到粥棚分队</button>".into()
        } else if city.grain < city.daily_grain_need() * 10.0 {
            format!("<h3>仓粮转紧</h3><p>以今夜用量估算，主仓还能撑约 {:.0} 日。买粮要等船回；请赈要看朝誉。</p>\
                <button type=\"button\" data-act=\"guide-order\" data-id=\"buygrain\" data-i=\"2\">查看购粮</button>\
                <button type=\"button\" data-act=\"guide-order\" data-id=\"relief\" data-i=\"1\">查看请赈条件</button>",
                city.grain / city.daily_grain_need().max(1.0))
        } else if city.day >= 3 && !watch.busy(Lane::Dike) && city.sections.iter().any(|section| section.hazard > 0.30) {
            "<h3>有堤段需要查险</h3><p>新土下的渗流会削弱堤脚。查过险情，再决定哪里值得增筑或压护。</p>\
                <button type=\"button\" data-act=\"guide-order\" data-id=\"inspect\" data-i=\"0\">查看巡堤差令</button>".into()
        } else {
            String::new()
        };
    }
    show("field-guide", !cue.is_empty());
    if !cue.is_empty() { set_html("field-guide", &cue); }
}

fn order_lack(city: &City, watch: &Watch, order: &OrderDef, bank: Option<usize>) -> Option<&'static str> {
    if watch.busy(watch::spec(order.id).lane) { return Some("已领别差"); }
    if city.ap == 0 { return Some("今日差令已用完"); }
    if bank.is_some_and(|i| city.sections[i].dike >= DIKE_CAP - 0.01) { return Some("此段堤已高极"); }
    city.can_order(order.id).err()
}

fn render_council(city: &City, accords: &Accords, side: usize) {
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
        format!("<button type=\"button\" class=\"accord-favor\" data-act=\"favor\" data-id=\"{}\">讨旧人情 · {favor}</button>", group.name)
    } else { String::new() };
    let note = reason.filter(|_| !active).map_or_else(String::new, |why| format!("<p class=\"dispatch-warning\">{why}</p>"));
    let (want, hold) = faction_agenda(side);
    let effect = faction_effect(city, side);
    let allied = city.polity.ultimatum.filter(|u| u.a == side || u.b == side).map(|u| {
        let other = if u.a == side { u.b } else { u.a };
        format!("<p class=\"dispatch-warning\">眼下与{}联手，第{}日等县里答复。</p>", SIDES[other].name, u.due)
    }).unwrap_or_default();
    show("order-book", true);
    set_text("order-room", "五方议事");
    set_text("ord-sub", state);
    set_html("orders", &format!(
        "<div class=\"accord-tabs\" role=\"group\" aria-label=\"议事对象\">{tabs}</div>\
         <section class=\"accord-sheet\" aria-label=\"{}的约定\">\
         <div class=\"accord-person\">{portrait}<div><h3>{}</h3><span>信任 {:.0}</span></div></div>\
         <p class=\"accord-voice\">{}</p>\
         <dl><div><dt>所求</dt><dd>{}</dd></div><div><dt>所恃</dt><dd>{}</dd></div>\
         <div><dt>此时</dt><dd>{}</dd></div>\
         <div><dt>{}</dt><dd>{}</dd></div><div><dt>县里</dt><dd>{}</dd></div>\
         <div><dt>期限</dt><dd>第 {} 日夜前办完</dd></div></dl>{allied}{note}{walkthrough}\
         <div class=\"dispatch-actions\">{use_favor}<button type=\"button\" data-act=\"council-close\">返回差务</button>{sign}</div></section>",
        group.name, group.speaker, trust, group.ask, want, hold, effect,
        if active { "已交" } else { "愿出" }, group.advance,
        Accords::target(side, promise), promise.due
    ));
}

/// 邻县簿：三家各自的来信、关系与上次往来；回信即动朝誉。
fn render_neighbors(city: &City, watch: &Watch) {
    show("order-book", true);
    set_text("order-room", "邻县簿");
    let pending = city.neighbors.pending();
    let sub = if pending > 0 { format!("{pending} 封待覆") } else { "暂无来信".to_string() };
    set_text("ord-sub", &sub);
    let mut html = format!(
        "<p class=\"dispatch-context\">朝誉 {:.0} · 三县均值 {:.0} · 第 {} 日抚台下考，按当下来往预计 {:+.1}。报灾请赈要朝誉 45，低于 15 罢官，65 以上部议从优。</p>",
        city.court, city.neighbors.avg(), city.neighbors.exam_day, city.neighbors.projected()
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
                        (neighbors::Aid { county: i, kind: ask.kind, half }).work()
                            .map_or(String::new(), |(_, hours, _)| format!(" · {hours}小时"))
                    };
                    let detail = lack.map_or(String::new(), |why| format!(" · {why}"));
                    format!("<button type=\"button\" data-act=\"{action}\" data-i=\"{i}\"{comment}>{label}{duration}{detail}</button>")
                }).collect::<String>();
                let full = neighbors::full_text(ask.kind);
                let half = neighbors::half_text(ask.kind).map_or(String::new(), |text| format!("<p class=\"nb-cost\">{text}</p>"));
                body.push_str(&format!(
                    "{}<p class=\"nb-ask\">{message}</p><p class=\"nb-cost\">{full}</p>{half}\
                     <div class=\"nb-actions\">{controls}</div><p class=\"nb-due\">限第 {} 日夜前回覆</p>",
                    crate::folio::picture(crate::folio::neighbor(ask.kind)),
                    ask.due.saturating_sub(1),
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

fn render_order_book(city: &City, watch: &Watch, plan: bool, place: u8, draft: Option<Draft>) {
    show("order-book", plan);
    if !plan { return; }
    let (place_name, context) = match place {
        0 => ("堤上差务", format!("点河图上的堤段，查看堤势并拟批加筑。河埠尚存秸料 {} 垛。", city.bundles)),
        1 => ("衙内差务", format!("库银 {} 两，可调夫役 {} 人。水报、赈请与调役都从这里发。", fmt_n(city.silver), fmt_n(city.labor))),
        _ => ("市井差务", format!("仓粮 {} 石，今夜约需 {} 石。市上米价 {:.2} 两一石。", fmt_n(city.grain), fmt_n(city.daily_grain_need()), city.price)),
    };
    let was_drafting = el("order-draft-title").is_some();
    set_text("order-room", place_name);
    set_text("ord-sub", if draft.is_some() { "待落签" } else { "" });
    if let Some(draft) = draft {
        set_html("orders", &draft_html(city, watch, draft));
        if !was_drafting { focus("order-draft-title"); }
        return;
    }
    let mut html = format!("<p class=\"dispatch-context\">{}</p>", context);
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

fn draft_html(city: &City, watch: &Watch, draft: Draft) -> String {
    let od = draft.order;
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
        "granary" => format!("粜粮千四百石 · 得银 {:.0}", city.sell_gain()),
        "buygrain" => format!("籴粮二千二百石 · 银 {:.0}", city.buy_cost()),
        "buyfascines" => format!("买回三垛秸料 · 料价随米价（今 {:.0} 两）", city.order_silver("buyfascines")),
        "dike" if city.fac("河工") < 28.0 || city.day < city.polity.work_slow => "河工离心，这次加高幅度会明显减少；新土仍会藏患。".to_string(),
        "dike" if city.strategy == 3 => "堤愈高，增筑见效愈薄。缮完故堤可多压两成，新土藏患减半。".to_string(),
        "dike" => "堤愈高，增筑见效愈薄；同一段两日内再压，新土未实，反添渗患。".to_string(),
        "canal" if city.strategy == 2 => "水位约退 0.62 丈；渠水淹田，米价随之上浮。".to_string(),
        "sacrifice" => "民心 +8；河工分胙守夜，两日内隐患少长。".to_string(),
        _ => od.fx.to_string(),
    };
    let mut field = String::new();
    let target = draft.bank.map_or("", |i| {
        let sec = &city.sections[i];
        field = format!("<p class=\"dispatch-context\">堤顶 {:.2} 丈，迎水 {:.2} 丈，堤身浸透 {:.0}。</p>", sec.dike, city.pressure(i), sec.wet);
        SEC_NAMES[i]
    });
    let lack = order_lack(city, watch, od, draft.bank);
    let timing = if watch.busy(spec.lane) {
        crew_status(watch, spec.lane)
    } else if lack.is_some() {
        "尚未派出".into()
    } else {
        format!("现在发令，预计{}", arrival(watch, watch.time + spec.hours))
    };
    let warning = lack.map_or(String::new(), |reason| format!("<p class=\"dispatch-warning\">{}</p>", reason));
    format!(
        "<section class=\"dispatch-draft\" aria-labelledby=\"order-draft-title\">\
         <h3 id=\"order-draft-title\" tabindex=\"-1\">{}{}</h3>{}\
         <dl><div><dt>交办</dt><dd>{} · {}小时</dd></div>\
         <div><dt>支用</dt><dd>{}</dd></div><div><dt>回报</dt><dd>{}</dd></div></dl>\
         <p class=\"dispatch-effect\">{}</p><div class=\"dispatch-impact\">{}</div>{}\
         <div class=\"dispatch-actions\"><button data-act=\"order-cancel\">暂不发令</button>\
         <button class=\"seal-order\" data-act=\"order-stamp\"{}>落签发令</button></div></section>",
        target, od.name, field, spec.lane.word(), spec.hours, cost, timing,
        fx, fac_html(od.fac), warning, if lack.is_none() { "" } else { " disabled" }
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
    format!("{perk}{domineer}")
}

fn thread_html(city: &City) -> String {
    const NAMES: &[(&str, &str)] = &[
        ("ev_crowded", "城内拥挤"),
        ("ev_gate_cry", "城外哭声"),
        ("ev_farm_widow", "田里只剩妇人"),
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

/// 汛情栏的主轴：下一场汛峰还有几日、到时会涨到哪，以最薄一段算守不守得住。
fn crest_card_html(city: &City) -> String {
    let Some(c) = city.crest_outlook() else {
        return "<div class=\"crest calm\"><div class=\"cc-top\"><span class=\"cc-tag\">汛情</span><b>汛期已过</b></div>\
                <div class=\"cc-out\">水势在落，只剩堤身要养。</div></div>"
            .to_string();
    };
    let k = city.critical_bank();
    let sec = &city.sections[k];
    // 只拿玩家看得见的堤高算：暗藏的管涌、裂缝要巡堤才查得出，不能先漏给他。
    let room = sec.dike - c.reach;
    let pct = (c.reach / sec.dike * 100.0).clamp(0.0, 100.0);
    let (cls, verdict) = if room <= 0.0 {
        ("hot", format!("以{}计，水头到时会漫过堤顶 <b>{:.1} 尺</b>", SEC_NAMES[k], -room * 10.0))
    } else if room < 0.5 {
        ("hot", format!("以{}计，只剩 <b>{:.1} 尺</b> 余量", SEC_NAMES[k], room * 10.0))
    } else if room < 1.1 {
        ("warm", format!("以{}计，余 <b>{:.0} 尺</b>，撑得勉强", SEC_NAMES[k], room * 10.0))
    } else {
        ("", format!("以{}计，余 <b>{:.0} 尺</b>，可守", SEC_NAMES[k], room * 10.0))
    };
    let when = match c.days {
        0 => "今日".to_string(),
        1 => "明日".to_string(),
        n => format!("{} 日后", n),
    };
    let peak = if c.peak_in > c.days {
        format!("，峰在 {} 日后", c.peak_in)
    } else {
        String::new()
    };
    let sure = if c.sure {
        String::new()
    } else {
        "<span class=\"cc-guess\" title=\"没买塘报：上游水头只是按常年汛势估的，未必准到尺\">师爷估</span>".to_string()
    };
    format!(
        "<div class=\"crest {cls}\">\
         <div class=\"cc-top\"><span class=\"cc-tag\">下一场汛峰</span><b>{name}</b>{sure}<em>{when}{peak}</em></div>\
         <div class=\"cc-mid\"><span>峰前再涨 <b>{rise:.1} 尺</b></span><span>峰顶水位 <b>{reach:.2} 丈</b></span></div>\
         <div class=\"cc-bar\"><i style=\"width:{pct:.0}%\"></i></div>\
         <div class=\"cc-out\">{verdict}</div>\
         <div class=\"cc-act\">{advice}</div>\
         </div>",
        cls = cls,
        name = c.name,
        sure = sure,
        when = when,
        peak = peak,
        rise = c.rise * 10.0,
        reach = c.reach,
        pct = pct,
        verdict = verdict,
        advice = crest_advice(city, k, room, &c),
    )
}

/// 峰前只指一件事：眼下最要紧的那件。
fn crest_advice(city: &City, k: usize, room: f64, c: &CrestOutlook) -> String {
    let name = SEC_NAMES[k];
    if city.fac("河工") < 30.0 {
        return "河工已不肯出力，此时加筑也压不实。先寻个由头把人心安抚住。".to_string();
    }
    if room < 0.8 {
        if city.sections[k].dike >= DIKE_CAP - 0.02 {
            return format!("{name}已筑到顶。只能浚河、开渠把水头让开，或备料等着挂缆。");
        }
        let need = ((0.6 - room).max(0.0) * 10.0 / 4.0).ceil().max(1.0) * 4.0;
        let head = if room <= 0.0 { "照眼下的涨势，峰顶会压过堤顶。" } else { "" };
        return format!("{head}峰前只剩 {:.0} 尺余量。一次加筑添四尺，这几日先把{name}补高约{need:.0}尺。", room.max(0.0) * 10.0);
    }
    if city.bundles < 2 {
        return "余量还够，可口门一开就没料。先赴邻埠买回三垛秸料。".to_string();
    }
    if c.days <= 2 && city.sections[city.weakest()].wet > 62.0 {
        return format!("{name}堤身已浸透，趁这一两日巡一遍，别让隐患在峰前冒头。");
    }
    if room < 1.6 {
        return format!("余量不算宽。峰前别再抽{name}的人去别处，先把料备足。");
    }
    if c.days > 4 {
        return "还有几日工夫。加筑之外，浚河把水位压下去，比死守更省人。".to_string();
    }
    "余量够过这一场。把人力匀去巡堤、备料，别拖到最后一日赶工。".to_string()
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

fn season(day: u32) -> &'static str {
    match day {
        1..=30 => "伏汛将至",
        31..=56 => "伏汛",
        57..=75 => "秋汛渐近",
        _ => "秋汛",
    }
}

fn cn_wan(v: f64) -> String {
    if v >= 10000.0 {
        format!("{:.2}万", v / 10000.0)
    } else {
        format!("{:.0}", v)
    }
}

/// 一张人物卡：小像、身份、所求，外加一条可查的星图词。
pub fn cast_html(p: &Persona) -> String {
    let term = if p.term.is_empty() {
        String::new()
    } else {
        format!(
            "<button type=\"button\" class=\"gloss-chip cast-term\" data-gloss-term=\"{}\" title=\"在星图里查看『{}』\">星图 · {}</button>",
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
        "opening" => Some(("opening", "xiangfu", "展开师爷案上的祥符图", "馆藏原图 · 南在上，北在下")),
        "xiangfu_names" => Some(("names", "county", "看三十一堡与张家湾", "同一处地名 · 对照清代奏档")),
        "xiangfu_supply" => Some(("supply", "county", "看朱仙镇与祥符城", "县志所记南向驿道 · 对照角色来路")),
        "peak1" => Some(("westwall", "county", "看水从哪边冲来", "洪势逼近城墙西北角")),
        "riot" | "relief_queue" | "relief_visit" | "relief_wait" | "bandits" | "return_check" | "return_ferry" =>
            Some(("westlow", "county", "看西洼和城墙的位置", "游戏里的低地与返村路线")),
        "village_bank" | "review" | "restart_land" =>
            Some(("westlow", "county", "认一认城西低地", "府城方位 · 西洼为剧情地点")),
        "river" => Some(("names", "county", "看决口与省城的方位", "三十一堡、开封府城与黄河故道")),
        _ => None,
    };
    show("m-atlas", map.is_some());
    if let Some((topic, image, label, caption)) = map {
        set_html("m-atlas", &format!(
            "<button type=\"button\" class=\"atlas-excerpt\" data-atlas-open=\"{topic}\" aria-haspopup=\"dialog\">\
             <img src=\"./assets/atlas/{image}.webp\" alt=\"\" ><span><strong>{label}</strong>\
             <small>{caption}</small></span></button>",
        ));
    }
}

pub fn show_event(ev: &EventDef, city: &City, watch: &Watch, step: usize, known: &[&'static str]) {
    // 每一场戏都挂在同一根轴上：离下一场汛峰还有几日。
    let mut kicker = ev.kicker.to_string();
    if let Some(c) = city.crest_outlook() {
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
        let plate = crate::folio::event(ev.id);
        let bank = (ev.id == "crack").then_some(1);
        set_html("m-folio", &format!("{}{}", crate::folio::picture(plate), crate::folio::situation_on_bank(plate, city, bank)));
    }
    let archive = ev.source.contains("洪涝档案史料") || ev.source.starts_with("对照1841—")
        || events::chapter_pending(ev.id).is_some();
    let quotation = format!("{}<cite>{}</cite>", ev.quote, ev.source);
    set_html("m-quote", &quotation);
    if step == 0 {
        set_html("m-evidence-note", &quotation);
        if let Some(details) = el("m-evidence") { let _ = details.remove_attribute("open"); }
    }
    show("m-evidence", archive);
    // 有人开口，就一拍一拍走：生面孔先亮身份，再说话；没有人，就只留一段旁白。
    let live = events::dialogue(ev.id);
    let beats = events::beats(ev.id, known);
    let total = beats.len();
    let end = step + 1 >= total;
    let stage = events::stage(ev.id);
    set_text("m-stage", stage);
    show("m-stage", !stage.is_empty());
    render_story_map(ev.id);
    let mut dlg = String::new();
    for (i, beat) in beats.iter().enumerate().take((step + 1).min(total)) {
        let past = if i + 1 < (step + 1).min(total) { " past" } else { "" };
        match beat {
            events::Beat::Cast(p) => {
                dlg.push_str(&format!(
                    "<div class=\"cast-beat{}\">{}</div>",
                    past,
                    cast_html(p)
                ));
            }
            events::Beat::Line(l) => {
                let p = crate::cast::find(l.who);
                dlg.push_str(&format!(
                    "<div class=\"dlg{}\" data-camp=\"{}\"><div class=\"dlg-who\"><span class=\"who\">{}</span>\
                     <button type=\"button\" class=\"thumb\" data-act=\"cast\" data-id=\"{}\" title=\"看{}的来历\">{}</button></div><p>{}</p></div>",
                    past,
                    l.camp,
                    l.who,
                    l.who,
                    l.who,
                    crate::cast::bust(p),
                    l.text
                ));
            }
        }
    }
    if !end {
        dlg.push_str(&format!(
            "<div class=\"dlg-next\"><span class=\"beatno\">第 {} 拍 / 共 {} 拍</span>\
             <button class=\"next\" data-act=\"dlgnext\">继续 ▸</button>\
             <button class=\"skip\" data-act=\"dlgskip\">跳至决断</button></div>",
            step + 1,
            total
        ));
    }
    set_html("m-dlg", &dlg);
    set_text("m-body", if live.is_empty() { ev.body } else { "" });
    show("m-body", live.is_empty());
    show("m-quote", !archive && ev.id != "opening" && !ev.id.starts_with("xiangfu_"));
    let context = events::decision_context(ev.id);
    set_text("m-brief", context);
    show("m-brief", end && !context.is_empty());
    let mut o = String::new();
    if end {
        for (i, op) in ev.opts.iter().enumerate() {
            let lack=events::option_lack(city, ev, i, watch);
            let assignment = events::work(ev, i);
            let detail = if let Some(reason) = lack {
                    assignment.and_then(|(lane, _, _)| watch.active(lane))
                        .map_or_else(|| reason.to_string(), |job| format!(
                            "{reason} · {}，{}", job.name(), arrival(watch, job.due)))
                } else if let Some((lane, hours, _)) = assignment {
                    format!("{} · {}领差，约 {hours} 小时回报", op.detail, lane.word())
                } else { op.detail.to_string() };
            o.push_str(&format!(
                "<button class=\"opt\" data-act=\"opt\" data-i=\"{}\"{}><div class=\"ol\">{}</div>\
                 <div class=\"od\">{}<span class=\"ofac\">{}</span></div></button>",
                i,
                if lack.is_none() { "" } else { " disabled" },
                op.label,
                detail,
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

/// 左侧「到任头七日」任务条：把前七天只修堤的空档补上。
pub const LEAD_LEN: usize = 7;

pub fn lead(done: &[bool; LEAD_LEN], watch: &Watch, day: u32) {
    let all = done.iter().all(|d| *d);
    show("lead-panel", !(all && day > 12));
    let n = done.iter().filter(|d| **d).count();
    set_text("lead-progress", &format!("{n}/{LEAD_LEN}"));
    const ITEMS: [(&str, &str, &str, &str, &str, u32); LEAD_LEN] = [
        ("给险段加筑", "堤上", "先比水位与堤顶，再决定要不要落印。等河工回报，看看涨了多少。", "查看险段与工料", "漫顶", 1),
        ("清点仓粮", "衙内", "亲点一回要一小时。点完就能看存粮还能供几日。", "去仓房", "仓粮", 1),
        ("问清谁领不到粮", "市井", "走访粥棚，听守棚的人说哪里挤、哪几户还没领到。", "去粥棚", "粥厂", 2),
        ("听一家开价", "衙内 · 五方议事", "先看对方能给什么，再看官府要付什么。立约前可以换一家谈。", "开议事簿", "输赈", 2),
        ("买一封塘报", "衙内 · 差房", "对照银钱和送达时辰。收到回报，才能用较准的水情排班。", "查看购报拟批", "塘报", 3),
        ("留三百石应急粮", "衙内", "先清点今日仓粮，再转运至高仓。到仓后可另行取回。", "去高仓转运", "高仓", 4),
        ("签第一张约", "衙内 · 五方议事", "先看对方给多少、县里到期要办完什么。把能兑现的约写进约簿。", "去谈一张约", "知县", 5),
    ];
    let pending = [
        watch.active(Lane::Dike).filter(|job| matches!(job.work, Work::Order(order) if order.def.id == "dike")),
        watch.active(Lane::Magistrate).filter(|job| matches!(job.work, Work::Personal(Task::CountGrain))),
        watch.active(Lane::Magistrate).filter(|job| matches!(job.work, Work::Personal(Task::VisitShelter))),
        None,
        watch.active(Lane::Office).filter(|job| matches!(job.work, Work::Order(order) if order.def.id == "report")),
        watch.active(Lane::Magistrate).filter(|job| matches!(job.work, Work::Personal(Task::StoreGrain))),
        None,
    ];
    let first_open = (0..LEAD_LEN).find(|&i| !done[i] && pending[i].is_none() && day >= ITEMS[i].5);
    let mut current = String::new();
    if let Some(i) = first_open {
        let (name, place, instruction, action, term, _) = ITEMS[i];
        current.push_str(&format!(
            "<small>{place}</small><h3>{name}</h3><p>{instruction}</p>\
             <div class=\"lead-actions\"><button type=\"button\" data-act=\"lead-go\" data-id=\"guide\" data-i=\"{i}\">{action}</button>\
             <button type=\"button\" class=\"gloss-chip\" data-gloss-launch data-gloss-name=\"{term}\">查「{term}」</button></div>"
        ));
    } else if all {
        current.push_str("<h3>七件事都过手了</h3><p>此后可在回执里查书证、费用和差事结果。</p>");
    } else {
        current.push_str("<h3>接下来可照常视事</h3><p>可以接报、巡堤，或候至有事。下方可展开七件事，提前办理。</p>");
    }
    for (i, job) in pending.iter().enumerate() {
        if let Some(job) = job.filter(|_| !done[i]) {
            current.push_str(&format!("<p class=\"lead-pending\">{} · 预计第 {} 日 {:02}:00 回报</p>",
                ITEMS[i].0, job.due / 24 + 1, job.due % 24));
        }
    }
    set_html("lead-current", &current);
    let mut list = String::new();
    for (i, (name, place, _, _, _, from)) in ITEMS.iter().enumerate() {
        let class = if done[i] { "done" } else if Some(i) == first_open { "now" } else { "" };
        let tag = if done[i] { "已办".to_string() } else if pending[i].is_some() {
            "等回报".to_string()
        } else if day < *from { format!("建议第{from}日") } else { "可办".to_string() };
        let disabled = if done[i] || pending[i].is_some() { " disabled" } else { "" };
        list.push_str(&format!(
            "<li class=\"lead-item {class}\"><button type=\"button\" data-act=\"lead-go\" data-id=\"guide\" data-i=\"{i}\"{disabled}>\
             <i aria-hidden=\"true\"></i><b>{name}</b><em>{tag}</em><small>{place}</small></button></li>"
        ));
    }
    set_html("lead-list", &list);
}

/// 摊开「知县亲办」折页并滚到眼前，任务条点进去就能动手。
pub fn open_personal(target: &str) {
    if let Some(fold) = el("personal-fold") {
        let _ = fold.set_attribute("open", "");
    }
    if let Some(board) = el("personal-board") {
        let _ = board.set_attribute("data-guide-target", target);
        board.scroll_into_view();
    }
}

/// 新手十步。只第一遭入城时出现。
pub const TUT_STEPS: usize = 10;

pub fn tutorial(step: usize) {
    if step == 0 {
        set_html("tut-inner", r#"
            <h4>先接东堤来报</h4>
            <p>你是祥符知县。堤上有人等差令，仓里和粥棚也在等你过问。</p>
            <ol class="tut-first">
              <li><b>先听来报</b><span>老杜会说哪处遇险、哪几家还在滩上。先定怎么救急。</span></li>
              <li><b>再去办差</b><span>批完来报，左栏「到任头七日」会带你验堤、点仓。</span></li>
              <li><b>等人回报</b><span>派完差，可接着办旁的事，或点「候至有事」。</span></li>
            </ol>
            <div class="tutrow"><button class="skip" data-act="tutnext">翻阅须知</button><button class="skip" data-tour-open aria-haspopup="dialog">看界面位置</button><button data-act="tutdone">去接东堤来报</button></div>"#);
        show("tut", true);
        return;
    }
    const STEPS: &[(&str, &str, &str)] = &[
        ("二 · 四段堤与隐患", "想加高哪一段，就在河图上点那段堤。拟批时先看堤顶与迎水的高度，再决定是否发河工。", "加筑会占用河工，新土完工后也要巡查。夜里有闷响、堤脚冒浑水，就派巡堤或亲自去勘：隐患不查，迟早成决口。"),
        ("三 · 五方议事与立约", "点上方『五方议事』，找乡绅借粮、请邻村出人，或跟船户商量脚钱。对方先垫粮银，县里须在期限前办成指定的差事。", "城中的『约』会记下到期日；收到回报才算兑现，失约则记一笔旧怨。人情只有几份，讨一次少一次。"),
        ("四 · 五方的算盘", "每一方都有所求：士绅要米价，农户要丁壮，商贾要船脚，流民要粥棚，河工要料钱。点开任一方，先看他所求、所恃。", "同一件事得罪两方，他们会联手给你一个期限。到期不答复，就罢市、抗役或抢粮；也可以私下安抚一方，让同盟先散，被抛下的一方会记恨。"),
        ("五 · 秤与实惠", "向一方示好，不只是消气：河工肯卖力，加筑多出一截、少藏暗患；商贾肯让路，浚河、开渠、籴粮都便宜；士绅肯出面，工价也压得下来。点开任一方看『此时』，就知道他此刻能给你什么。", "但一方太盛、一方太弱，城栏会亮『势倾』：人心被两边拉扯着日损，强的一方还要来分你的税、抬你的价、涨你的工钱。五方都过得去，比一方独大划算。"),
        ("六 · 米价与疫气", "米价高，民心一日日往下磨；开仓平粜能压价，却得罪商贾，籴粮则把价再抬高。疫气从洪水、饥荒和棚户拥挤里来。", "施药、掩骼、煮粥、分棚错队都能压疫。疫重了，商税也收不上，城会一点点空下去。购塘报还能提前知道上游水头，堵口与巡堤才排得开。"),
        ("七 · 朝誉与朝廷", "朝誉是你的官声。报灾请赈、输粟助漕能换粮银与朝誉；御史二十日一考成，奏报不实会被追问。", "请赈要朝誉四十五以上。朝誉低于十五，堤未决、城未破，弹章也会先到——那是罢官。"),
        ("八 · 数字与红线", "栏里的数字不是分数，是接下来会发生什么。民心低于三十四，人会连夜离城；疫气过四十八，开始病死。", "朝誉四十五才够报灾请赈，四十五至六十四赈项折减，六十五以上部议从优；低于十五，弹章会先到。水位只看一件事：距堤顶还剩几尺。"),
        ("九 · 决口与堵口", "真决了口，先定河势：挽归故道、改行新河，或弃外郭保内城。定了河势才谈堵口。", "堵口三步：挂缆、巡堤验漏、填漏压实。每步耗秸料与夫役；秸料按垛买，料价随米价一起涨。"),
        ("十 · 未了之事与结局", "今天图省事欠下的，明日会来讨：开的仓、借的银、赶的工，都记在『未了之事』里。", "点正文里的词看解释，点『星图』沿线索查出处。新见词汇会在图上点亮。百日之内，决口两次、民变、城空或罢官，都会提前收场。"),
    ];
    let (title, a, b) = STEPS[step.min(TUT_STEPS - 1) - 1];
    const TOPICS: &[&[(&str, &str)]] = &[
        &[("crest", "汛峰余量"), ("places", "四段堤入口")],
        &[("council", "五方议事"), ("watch", "看回报")],
        &[("council", "五方议事"), ("neighbors", "邻县来信")],
        &[("council", "五方议事"), ("morale", "民心")],
        &[("market", "米价"), ("plague", "疫气"), ("personal", "知县亲办")],
        &[("court", "朝誉"), ("office", "签押房")],
        &[("morale", "民心"), ("plague", "疫气"), ("crest", "汛峰余量")],
        &[("breach", "堵口工序"), ("watch", "衙门时牌")],
        &[("receipts", "回执"), ("glossary", "星图")],
    ];
    let links = TOPICS[step.min(TUT_STEPS - 1) - 1].iter().map(|(key, name)| {
        format!("<button type=\"button\" data-tour-open=\"{key}\" aria-haspopup=\"dialog\">{name}在哪</button>")
    }).collect::<String>();
    let dots = (0..TUT_STEPS)
        .map(|i| format!("<i class=\"{}\" ></i>", if i == step.min(TUT_STEPS - 1) { "on" } else { "" }))
        .collect::<String>();
    let btn = if step + 1 >= TUT_STEPS {
        "<button data-act=\"tutdone\">知道了，升堂</button>"
    } else {
        "<button data-act=\"tutnext\">下一步</button>"
    };
    set_html(
        "tut-inner",
        &format!(
            "<div class=\"epi\">新到任 · 须知</div><h4>{}</h4>\
             <p>{}</p><p class=\"t2\">{}</p><div class=\"tut-locations\">{}</div>\
             <div class=\"dots\">{}</div>\
             <div class=\"tutrow\"><button class=\"skip\" data-act=\"tutdone\">跳过</button>{}</div>",
            title, a, b, links, dots, btn
        ),
    );
    show("tut", true);
}

pub fn hide_tutorial() {
    show("tut", false);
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
         <h1>百日雨</h1>\
         <p class=\"lead\">你是祥符知县顾衡。五更未过，黄河涨了。门房还没点灯，报信的人已经敲了三下门。</p>\
         <div class=\"home-actions\">{resume}{start}<button class=\"trial\" data-act=\"gate-demo\">试演：南门抢险</button><button class=\"trial\" data-act=\"demo\">试演：料船与合龙</button></div>\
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
    let alive = city.pop / city.pop0;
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
             <p class=\"tale end-note\">城中人口约为初时之 {} 成，累计迁出 {} 人。民心 {:.0}，朝誉 {:.0}。</p>\
             <div class=\"folio-ending-actions\"><button type=\"button\" data-act=\"county-book\" aria-haspopup=\"dialog\">翻阅本局回执</button><button type=\"button\" data-act=\"restart\">再守一夏</button></div>",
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
            (alive * 10.0).round() as i64,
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
