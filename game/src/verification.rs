//! 人文核验的本局读数，以及用正局差务验证市粮、候诊的独立练习。

use crate::game::{self, City, Msg, fmt_n};
use crate::ui;

#[derive(Clone, Copy)]
pub enum Scenario {
    Market,
    Clinic,
}

impl Scenario {
    pub fn day(self) -> u32 {
        match self { Self::Market => 38, Self::Clinic => 21 }
    }

    pub fn prepare(self, city: &mut City) {
        match self {
            Self::Market => {
                city.market_stock = 1.5;
                city.price = 0.54;
                city.grain = 8000.0;
                city.flood = 2.0;
            }
            Self::Clinic => {
                city.clinic_waiting = 18;
                city.plague = 12.0;
                city.sheltered = 3200.0;
                city.flood = 3.0;
            }
        }
    }

    fn title(self) -> &'static str {
        match self { Self::Market => "粮铺断供与平粜", Self::Clinic => "病坊积压与施药" }
    }

    pub fn order(self) -> &'static str {
        match self { Self::Market => "granary", Self::Clinic => "medicine" }
    }

    fn prompt(self) -> &'static str {
        match self { Self::Market => "拟批开仓平粜", Self::Clinic => "拟批施药问疾" }
    }

    fn notice(self) -> &'static str {
        match self { Self::Market => "市粮断供", Self::Clinic => "病坊积压" }
    }
}

#[derive(Clone, Copy)]
pub struct Reading {
    stock: f64,
    price: f64,
    grain: f64,
    waiting: u32,
    plague: f64,
}

impl Reading {
    pub fn take(city: &City) -> Self {
        Self { stock: city.market_stock, price: city.price, grain: city.grain,
            waiting: city.clinic_waiting, plague: city.plague }
    }

    fn label(self, scenario: Scenario) -> String {
        match scenario {
            Scenario::Market => format!("市粮 {:.1} 日 · 米价 {:.2} 两／石 · 主仓 {} 石",
                self.stock, self.price, fmt_n(self.grain)),
            Scenario::Clinic => format!("待诊 {} 人 · 疫势 {:.2}", self.waiting, self.plague),
        }
    }
}

fn time_text(t: u32) -> String { format!("第 {} 日 {:02}:00", t / 24 + 1, t % 24) }

pub struct Trial {
    pub scenario: Scenario,
    start: Reading,
    report: Option<(u32, Reading)>,
    issued: Option<(u32, Reading)>,
    done: Option<(u32, Reading)>,
    receipt: Option<usize>,
}

impl Trial {
    pub fn new(scenario: Scenario, city: &City) -> Self {
        Self { scenario, start: Reading::take(city), report: None, issued: None, done: None, receipt: None }
    }

    pub fn note_report(&mut self, msg: &Msg, city: &City, time: u32) {
        if self.report.is_none() && msg.bulletin.is_some_and(|(_, title)| title == self.scenario.notice()) {
            self.report = Some((time, Reading::take(city)));
        }
    }

    pub fn issue(&mut self, city: &City, time: u32) {
        if self.issued.is_none() {
            self.issued = Some((time, Reading::take(city)));
        }
    }

    pub fn awaiting(&self, id: &str) -> bool {
        id == self.scenario.order() && self.issued.is_some() && self.done.is_none()
    }

    pub fn finish(&mut self, city: &City, time: u32, receipt: usize) {
        self.done = Some((time, Reading::take(city)));
        self.receipt = Some(receipt);
    }

    pub fn receipt(&self) -> Option<usize> { self.receipt }

    pub fn render(&self, city: &City, can_act: bool, drafting: bool) {
        let mode = self.scenario;
        let mut readout = String::new();
        let mut row = |label: &str, reading: Reading| {
            readout.push_str(&format!("<dl><dt>{label}</dt><dd>{}</dd></dl>", reading.label(mode)));
        };
        row("开局", self.start);
        if let Some((time, reading)) = self.report {
            row(&format!("{}夜结", time_text(time)), reading);
        }
        if let Some((time, reading)) = self.issued {
            row(&format!("{}落签", time_text(time)), reading);
        } else if self.report.is_none() {
            row("当前", Reading::take(city));
        }
        if let Some((time, reading)) = self.done {
            row(&format!("{}回报", time_text(time)), reading);
        }
        ui::set_text("verification-trial-title", mode.title());
        ui::set_html("verification-trial-values", &readout);
        let report = self.report.map_or(String::new(), |(time, _)| format!("{} 已收到「{}」。", time_text(time), mode.notice()));
        let next = if self.done.is_some() { "这道差已按正局规则结算。打开回执可核对实际变化。" }
            else if self.issued.is_some() { "已落签。候时遇到别处来报也会暂停，再按一次即可继续等差房回报。" }
            else if drafting { "拟批只展示工期和所需资源。请使用差务下方的「落签发令」。" }
            else if self.report.is_some() { "现在拟批差务；待回报后比较市粮或待诊有没有变化。" }
            else { "眼下是夜结前。过一小时，让正式结算产生来报。" };
        ui::set_text("verification-trial-next", &format!("{report}{next}"));
        ui::show("verification-trial-hour", can_act && !drafting && self.report.is_none() && self.issued.is_none());
        ui::show("verification-trial-order", can_act && !drafting && self.report.is_some() && self.issued.is_none());
        ui::show("verification-trial-wait", can_act && !drafting && self.issued.is_some() && self.done.is_none());
        ui::show("verification-trial-receipt", can_act && self.done.is_some());
        ui::set_text("verification-trial-order", mode.prompt());
        if let Some(button) = ui::el("verification-trial-order") {
            let _ = button.set_attribute("data-id", mode.order());
        }
    }
}

pub fn render_numbers(city: &City) {
    let bank = city.critical_bank();
    let margin = city.bank_clearance(bank);
    ui::set_text("verification-water", &format!("{}堤顶 {:.2} 丈 − 局部水势 {:.2} 丈 ≈ {:+.1} 尺",
        game::SEC_NAMES[bank], city.sections[bank].dike, city.pressure(bank), margin * 10.0));
    let daily = city.daily_grain_need();
    ui::set_text("verification-grain", &format!("{} 石 ÷ {:.1} 石／夜 ≈ {:.1} 夜",
        fmt_n(city.grain), daily, city.grain / daily.max(1.0)));
    if city.midseason_relief {
        ui::set_text("verification-market", &format!("市粮 {:.1} 日 · 每石 {:.2} 两", city.market_stock, city.price));
        ui::set_text("verification-market-rule", &format!(
            "周转粮到 {:.0} 日发预警，降到 {:.2} 日及以下开始记断供。平粜补市面，买粮船先补主仓。",
            game::MARKET_WATCH_STOCK, game::MARKET_EMPTY_STOCK));
        ui::set_text("verification-clinic", &format!("昨夜新到 {} 人 · 已接诊 {} 人 · 待诊 {} 人",
            city.clinic_new, city.clinic_seen, city.clinic_waiting));
        let delay = if city.clinic_pressure_enabled { "连续两夜积压会添疫势、减民心。" } else { "" };
        ui::set_text("verification-clinic-rule", &format!(
            "夜结：原待诊加新到，再减实际接诊。常设每夜最多接诊 {} 人，待诊到 {} 与 {} 人时分别来报。{}",
            game::CLINIC_CAPACITY, game::CLINIC_WATCH_COUNT, game::CLINIC_OVERLOAD_COUNT, delay));
    } else {
        ui::set_text("verification-market", &format!("每石 {:.2} 两", city.price));
        ui::set_text("verification-market-rule", "这份存档沿用开局时的米价规则。另开的核验局可查看新局的市粮断供。");
        ui::set_text("verification-clinic", &format!("疫势 {:.2}", city.plague));
        ui::set_text("verification-clinic-rule", "这份存档沿用开局时的疫势规则。另开的核验局可观察候诊和加诊。");
    }
}

pub fn render_mechanisms(
    city: &City, watch: &crate::watch::Watch, desk: &crate::magistrate::Desk,
    accounts: &crate::accounts::Accounts, accords: &crate::accord::Accords, story: &crate::story::Story,
    active: bool, can_dispatch: bool, gate_ready: bool,
) {
    use crate::watch::{Lane, LANES};

    let Some(panel) = ui::el("handbook-mechanisms") else { return; };
    if !active {
        let _ = panel.remove_attribute("data-readings");
        return;
    }
    let tightest = city.critical_bank();
    let nightly = crate::risk::projected_tax(city, watch, desk, accords);
    let (relief_grain, relief_silver, relief_grade) = game::relief_amount(city.court);
    let relief_day = city.relief_eligible_day();
    let available = if city.court < 45.0 { "朝誉不足 45".to_owned() }
        else if city.day < relief_day { format!("最早第 {relief_day} 日可请") }
        else if watch.busy(Lane::Office) { "差房还在当差".to_owned() }
        else if city.ap == 0 { "今日差令已用完".to_owned() }
        else { "可拟批".to_owned() };
    let receipt = accounts.latest_night().map(|entry| fmt_n(entry.posting.funds.silver))
        .map_or_else(|| "本局尚无夜账".into(), |amount| format!("昨夜实收 {amount} 两"));
    let need = city.daily_grain_need();
    let forecast = city.crest_outlook(watch.hour()).map(|outlook| {
        let time = if outlook.days == 0 { "今日".into() } else { format!("{} 日后起涨", outlook.days) };
        format!("{time} · 预计涨 {:.1} 尺", outlook.rise * 10.0)
    }).unwrap_or_else(|| "暂无下一轮预报".into());
    let jobs = LANES.iter().filter_map(|lane| watch.active(*lane)).map(|job| {
        let hours = job.due.saturating_sub(watch.time);
        format!("{} · {} 小时后回报", job.lane.word(), hours)
    }).collect::<Vec<_>>();
    let current_case = city.polity.ultimatum.map_or_else(|| "暂无联呈".into(),
        |notice| format!("第 {} 日答复", notice.due));
    let active_accords = accords.active.iter().flatten().count();
    // One read-only snapshot. Each line holds a node key and its formatted game value.
    let mut reading = String::new();
    let mut put = |key: &str, value: String| {
        use std::fmt::Write;
        let _ = writeln!(reading, "{key}\t{value}");
    };
    put("clock", format!("第 {} 日 · {:02}:00", city.day, watch.hour()));
    put("now", watch.time.to_string());
    put("night-due", (city.day * 24).to_string());
    put("ending-due", (game::DAYS * 24).to_string());
    put("rules", if city.civic_pressure { "current" } else { "legacy" }.into());
    put("neighbors-rule", if city.neighbors.historical { "current" } else { "legacy" }.into());
    put("market-rule", if city.midseason_relief { "stock" } else { "price-only" }.into());
    put("clinic-pressure", city.clinic_pressure_enabled.to_string());
    put("height-cap", format!("{:.1}", city.dike_cap()));
    put("tightest", tightest.to_string());
    put("weather", city.rain_text().into());
    put("rain", format!("雨势 {:.2}／1", city.rain));
    put("crest", forecast);
    put("report", if city.report > 0 { format!("有效期余 {} 日", city.report) } else { "当前无塘报".into() });
    put("water", format!("{:.2} 丈", city.water));
    for (i, bank) in city.sections.iter().enumerate() {
        put(&format!("margin-{i}"), format!("{:+.1} 尺", city.bank_clearance(i) * 10.0));
        put(&format!("height-{i}"), format!("{:.2} 丈", bank.dike));
        put(&format!("head-{i}"), format!("{:.2} 丈", city.pressure(i)));
        put(&format!("wet-{i}"), format!("{:.0}／100", bank.wet));
        put(&format!("margin-detail-{i}"), format!("堤顶 {:.2} 丈 − 折算水势 {:.2} 丈。当前综合险度 {}。",
            bank.dike, city.pressure(i), city.bank_risk(i).label()));
        put(&format!("height-detail-{i}"), city.bank_wear_reading(i));
        put(&format!("head-detail-{i}"), city.bank_head_components(i));
        let survey = desk.observation(crate::magistrate::Task::Survey(i));
        put(&format!("seep-{i}"), survey.map_or_else(|| "尚无亲勘回报".into(), |(time, _)| {
            format!("最近亲勘 · {}", crate::mechanism_links::time_label(*time, false))
        }));
        if let Some((_, note)) = survey {
            put(&format!("seep-detail-{i}"), format!("勘验时所见。{note}"));
        }
    }
    put("breach", format!("累计 {} 次", city.breach));
    put("mouth", if city.breach == 0 { "尚无口门" }
        else if !city.river_decided { "待定河势" }
        else { match city.mouth { 0 => "待挂缆", 1 => "待验漏", 2 => "待压实", _ => "已经合龙" } }.into());
    put("flood", if city.flood > 0.0 { format!("{:.1} 点", city.flood) } else { "城内无积水".into() });
    put("gate", if city.day > 12 { "南门抢险已过".into() }
        else if gate_ready { "已转砖近埠".into() }
        else { "转砖尚无办结回报".into() });
    put("strategy", city.strategy_name().into());
    put("patrol", if city.last_inspect == 0 { "尚无巡堤回报".into() } else { format!("最近第 {} 日巡堤", city.last_inspect) });
    put("patrol-detail", format!("当前巡堤 {} 两、10 人、河工 2 小时。先读险度和余量，再选巡护或增筑。",
        fmt_n(city.order_silver("inspect"))));
    put("diversion", format!("开渠约退 {:.1} 尺", city.canal_drop(city.strategy) * 10.0));
    put("diversion-detail", format!("本局开渠报价 {} 两。若办成时河工和水情与眼下一致，预计退 {:.1} 尺；已在抗役时水工会打折。",
        fmt_n(city.order_silver("canal")), city.canal_drop(city.strategy) * 10.0));
    put("riverchoice", if city.breach == 0 { "尚未决口" } else if !city.river_decided { "待定河势" }
        else if city.inner_only { "退守内城" } else if city.river_shift > 0.0 { "新路行河" } else { "复归故道" }.into());
    put("grain", format!("{} 石 · 约 {:.1} 夜", fmt_n(city.grain), city.grain / need.max(1.0)));
    put("rations", format!("{need:.1} 石／夜"));
    put("reserve", format!("{}／{} 石", fmt_n(desk.reserve), fmt_n(city.reserve_capacity())));
    put("reserve-available", fmt_n(desk.reserve));
    put("grain-detail", format!("现有主仓粮 {} 石，每夜约发 {} 石，高仓另存 {} 石。子正只从主仓支领。",
        fmt_n(city.grain), fmt_n(need), fmt_n(desk.reserve)));
    put("rations-detail", format!("现有主仓粮 {} 石，按眼下人口，每夜约发 {} 石。高仓粮可先启封再支给。",
        fmt_n(city.grain), fmt_n(need)));
    if city.midseason_relief {
        put("stock", format!("{:.1} 日", city.market_stock));
        put("shortage", format!("连续 {} 夜", city.market_shortage_nights));
        put("crowd", if city.market_crowd_reported() { "本轮已发聚众来报".into() }
            else if City::market_crowd_conditions(city.market_shortage_nights, city.price, city.porridge_relief_active()) {
                "当前满足聚众条件".into()
            } else { "本轮尚无聚众来报".into() });
        put("clinic", format!("{} 人待诊", city.clinic_waiting));
        let last_clinic = if city.clinic_last.is_empty() { "本局尚无病坊夜结。" } else { &city.clinic_last };
        let current = if city.clinic_waiting == 0 {
            "眼下没有积压。继续留意积水、棚地湿冷和拥挤。".to_string()
        } else {
            format!("若下次夜结仍有这么多人候诊，次晨将少到 {:.0} 名夫役。连续两夜有至少 26 人待诊会额外添疫势。",
                city.clinic_crew_loss(city.clinic_waiting))
        };
        put("clinic-detail", format!("{last_clinic} {current}"));
        put("clinic-now-detail", current);
        if city.clinic_waiting == 0 {
            put("clinic-now-action", "若还有积水、湿冷或拥挤，可先走访评估分棚，给新来的人留位置。".into());
        }
    }
    put("price", format!("{:.2} 两／石", city.price));
    let price_detail = if city.civic_pressure {
        let discount = city.market_hardship(city.price, city.market_stock) * 24.0;
        format!("粮铺周转 {:.1} 日。只按眼下米价和库存，米贵缺货一项会折商税约 {discount:.0}%。", city.market_stock)
    } else { String::new() };
    put("price-detail", price_detail);
    put("plague", format!("{:.1} 点", city.plague));
    if !city.plague_last.is_empty() {
        put("plague-detail", city.plague_last.clone());
        put("plague-now-detail", city.plague_last.clone());
    }
    put("shelter", format!("{} 人 · 占 {:.1}%", fmt_n(city.sheltered),
        100.0 * city.sheltered / city.pop.max(1.0)));
    put("population", format!("{} 口", fmt_n(city.pop)));
    let porridge = city.porridge_relief_ends().saturating_sub(city.day);
    let queues = city.shelter_queues_until().saturating_sub(city.day);
    put("porridge", if porridge > 0 { format!("赈粥余 {porridge} 夜") } else { "暂无近期赈粥".into() });
    let mut remaining = Vec::new();
    if porridge > 0 {
        remaining.push(format!("赈粥供食至第 {} 日夜结。", city.porridge_relief_ends() - 1));
    }
    if queues > 0 && (city.livelihood_watch || city.midseason_relief) {
        remaining.push(format!("分棚缓增余 {queues} 夜，至第 {} 日夜结。", city.shelter_queues_until() - 1));
    }
    if !remaining.is_empty() { put("porridge-detail", remaining.join("")); }
    put("morale", format!("{:.1}／100", city.morale));
    put("tax", format!("今夜约 {} 两", fmt_n(nightly.collected)));
    let tax_breakdown = accounts.latest_night().map_or("", |entry| entry.note.as_str());
    put("tax-detail", format!("{receipt}。{tax_breakdown} {}", nightly.note(true)));
    put("tax-now-detail", nightly.note(true));
    let tax_action = match nightly.main_loss().filter(|(_, loss)| loss.abs() >= 5.0).map(|(reason, _)| reason) {
        Some("街市积水") => "眼下大头是积水。口门未合时，合龙可减积水；如有中牟疏水来函，可比较班房与工期。先按短收入账给紧要差务留银。",
        Some("米贵缺货") => "眼下大头是米贵缺货。主仓留足口粮后可平粜补铺，也可按商约调搭船米。差房和渡船的工期分别核算。",
        Some("粮行罢市") => "眼下大头是罢市。去五方议事看罢市余期和粮行关系，先为紧要差务留足少收的银。平粜补货仍要核对主仓。",
        Some("疫势波及市面") => "眼下大头是疫势。从病坊候诊人数判断是否加诊，同时查积水、安置或缺粮。",
        Some(_) => "眼下的短收与城内五方有关。先看本次算到哪一方，再查这家的信任、旧怨和能兑现的约。",
        None => "以今夜试算比较昨夜实收，再用库银安排下一差。夜间局势变化后，实收会重新计算。",
    };
    put("tax-now-action", tax_action.into());
    put("silver", format!("{} 两", fmt_n(city.silver)));
    put("labor", format!("{} 人可调", fmt_n(city.labor)));
    put("work", format!("{} 道差令 · {} 班在忙", city.ap, jobs.len()));
    put("work-detail", if jobs.is_empty() { "各班当前均可查看拟批。".into() } else { jobs.join("；") });
    put("bundles", format!("{} 垛", city.bundles));
    put("factions", format!("最低 · {} {:.1}", city.angry().name, city.angry().value));
    put("factions-detail", crate::accord::SIDES.iter().map(|side| {
        format!("{} {:.0}", side.name, city.fac(side.name))
    }).collect::<Vec<_>>().join(" · "));
    put("accord", format!("{} 约在办 · {} 约已兑", active_accords, accords.kept));
    put("coalition", current_case);
    put("labor-petitions", city.labor_petitions.to_string());
    let conscription = city.conscription_outlook();
    put("conscript", format!("已办 {} 次", city.draft_count));
    put("conscript-detail", conscription.clone());
    if let Some(progress) = city.ultimatum_progress() {
        put("coalition-detail", format!("{} {progress}", city.ultimatum_text().unwrap_or_default()));
    } else {
        put("coalition-detail", conscription);
    }
    let (top, low, spread, loss, low_loss) = city.projected_tilt();
    let weak = city.power_pair().map_or(low, |(_, weak, _)| weak);
    put("tilt", format!("今夜预计扣民心 {loss:.2} 点"));
    let conflict = city.power_pair().and_then(|(strong, weak, gap)|
        crate::events::power_story(strong, weak).map(|event| (strong, weak, gap, event)));
    if conflict.is_some() {
        let day = crate::events::first_power_day(city).max(city.day + u32::from(watch.hour() >= 12));
        if day <= game::DAYS { put("tilt-conflict-due", (day * 24 - 12).to_string()); }
    }
    let conflict_note = conflict.map_or_else(
        || "目前没有满足门槛且尚未发生的两方争执。".to_owned(),
        |(strong, weak, gap, event)| {
            let day = crate::events::first_power_day(city).max(city.day + u32::from(watch.hour() >= 12));
            let timing = if day > game::DAYS { "已无后续午时检查。".into() }
                else { format!("若格局持续，最早第 {day} 日 12:00 检查；其他到时来报可能顺延。") };
            format!("可能起争执：{}与{}，相差 {gap:.1} 点，涉及《{}》。{timing}",
                city.factions[strong].name, city.factions[weak].name, event.title)
        });
    put("tilt-detail", format!("当前{} {:.1}、{} {:.1}。计入例行信任回调后，估相差 {spread:.1} 点；势倾这一项扣民心 {loss:.2} 点、{}信任 {low_loss:.2} 点。试算未计入之后的差务和来报。{conflict_note}",
        city.factions[top].name, city.factions[top].value, city.factions[low].name, city.factions[low].value, city.factions[low].name));
    let (tilt_advice, tilt_orders) = match weak {
        0 => ("先问士绅当前是否愿谈。粮充足且渡船能回报时，输粟办成会提高士绅信任。", "tribute"),
        1 => ("先停下新一轮征夫。巡堤办成可提高农户信任；主仓够用且粮行能承受时，再权衡平粜。", "inspect,granary"),
        2 => ("查粮行的购粮约和船期。购粮办结能提高商贾信任；反复平粜会磨掉这份配合。", "buygrain"),
        3 => ("先保棚户领得到粥，有病家等候则排施药。两件办成都会提高流民信任。", "porridge,medicine"),
        _ => ("问老杜目前能不能出力。先巡险脚，确实缺堤高时再加筑，这两类差务办成会提高河工信任。", "inspect,dike"),
    };
    put("tilt-now-action", tilt_advice.into());
    put("tilt-orders", tilt_orders.into());
    if can_dispatch && city.ending.is_none() {
        put("tilt-council", weak.to_string());
        put("coalition-council", city.polity.ultimatum.map_or(1, |u| u.a).to_string());
        put("conscript-council", "1".into());
    }
    let lists = |grudges: bool| city.factions.iter().map(|f| {
        format!("{} {}", f.name, if grudges { f.grudge } else { f.favor })
    }).collect::<Vec<_>>().join(" · ");
    put("favor", lists(false));
    put("grudge", lists(true));
    let (silver, grain) = city.next_levy_yield();
    put("levy", format!("下次约银 {} 两、粮 {} 石", fmt_n(silver), fmt_n(grain)));
    put("levy-detail", format!("已办 {} 次。士绅信任 {:.1}。发令扣民心 4；办成士绅信任 −12、农户 +3。",
        city.levy_count, city.fac("士绅")));
    if city.labor_petition().is_some() {
        put("coalition-now-action", "查看点役册的停征和留人试算。若人手不够，可从同一处请王里正通融；调人后再决定回田或留班。".into());
    }
    if city.ending.is_none() {
        use crate::risk::{self, Action, politics, recovery};
        use crate::magistrate::Task;

        let mut write_advice = |node: &str, advice: &politics::Advice| {
            put(&format!("{node}-repair-summary"), advice.summary.clone());
            for (i, step) in advice.steps.iter().enumerate() {
                let (act, id, index) = if can_dispatch {
                    match step.action {
                        Some(Action::Council(side)) => ("council", "", side),
                        Some(Action::Order(id, place)) => ("guide-order", id, place),
                        Some(Action::Bank(bank)) => ("field-dike", "guide", bank),
                        Some(Action::Field(task @ (Task::VisitShelter | Task::Survey(_)))) =>
                            ("guide-personal", task.action_id(), usize::from(task.place())),
                        Some(Action::Field(task)) => ("field-guide", task.action_id(), task.bank().unwrap_or(0)),
                        Some(Action::Case(id, _)) => ("county-open", "", id),
                        Some(Action::Neighbor) => ("neighbors", "", 0),
                        Some(Action::Accounts) => ("accounts-read", "book", 0),
                        Some(Action::Mouth | Action::Gate | Action::River) => ("scene", "", 0),
                        _ => ("", "", 0),
                    }
                } else { ("", "", 0) };
                put(&format!("{node}-repair-{i}"), format!("{}|{}|{}|{act}|{id}|{index}|{}",
                    step.title, step.status, step.effect, step.button));
            }
        };
        let labor = politics::petition(city, watch).or_else(|| politics::before_petition(city, watch, accords));
        if let Some(advice) = &labor {
            write_advice("conscript", advice);
            write_advice("coalition", advice);
        }
        if let Some(advice) = politics::tilt(city, watch, accords) { write_advice("tilt", &advice); }

        let alerts = risk::collect(city, watch, desk, accords, story, gate_ready);
        for alert in &alerts {
            let Some(node) = crate::mechanism_links::forecast_node(&alert.key) else { continue; };
            if node == "coalition" && (alert.key == "labor-repair" || city.labor_petition().is_some()) { continue; }
            if let Some(advice) = recovery::plan(node, Some(alert), city, watch, desk, accords, story) {
                write_advice(&format!("alert-{}", alert.key), &advice);
            }
        }
        for node in ["margin", "head", "wet", "seep", "height", "patrol", "water", "diversion", "mouth",
            "breach", "bundles", "grain", "reserve", "rations", "stock", "price", "shortage", "crowd",
            "porridge", "flood", "shelter", "population", "clinic", "plague", "morale", "tax", "silver",
            "court", "audit", "tribute", "labor", "factions", "coalition", "accord", "neighbors", "case", "gate"]
        {
            if node == "coalition" && labor.is_some() { continue; }
            let exact = alerts.iter().find(|a| crate::mechanism_links::forecast_node(&a.key) == Some(node));
            if let Some(advice) = recovery::plan(node, exact, city, watch, desk, accords, story) {
                write_advice(node, &advice);
            }
        }
        for i in 0..game::SEC_NAMES.len() {
            let key = format!("bank-{i}");
            let fallback = risk::Alert { key: key.clone(), topic: "堤防", title: String::new(), detail: String::new(),
                action: Action::Bank(i), due: city.day * 24, urgent: false };
            let alert = alerts.iter().find(|a| a.key == key).unwrap_or(&fallback);
            if let Some(advice) = recovery::plan("margin", Some(alert), city, watch, desk, accords, story) {
                write_advice(&format!("bank-{i}"), &advice);
            }
        }
    }
    put("neighbors", format!("{} 封待覆", city.neighbors.pending()));
    put("court", format!("{:.0}／100", city.court.floor()));
    put("summons", format!("朝誉 {:.0} · 调粮门槛 76", city.court.floor()));
    put("summons-detail", if city.day < 26 { "第 26 日 11:00 起检查府衙催拨河工粮。第 34 日的漕粮催科按固定日程。".into() }
        else { "府衙催拨河工粮还取决于当日事件排期和本局是否已发生过。第 34 日的固定催漕另算。".into() });
    put("relief", available);
    put("relief-detail", if city.court < 45.0 { "现时朝誉未到递奏门槛。".into() } else {
        format!("按现时朝誉估计，{relief_grade}可拨粮 {} 石、银 {} 两。到账按回报时的朝誉核定，并扣 9 点。",
            fmt_n(relief_grain), fmt_n(relief_silver))
    });
    put("tribute", format!("主仓 900 石 · 朝誉 +{:.0}", city.tribute_court_gain()));
    put("river-relief-balance", city.river_relief_balance.to_string());
    put("livelihood-balance", city.livelihood_balance.to_string());
    put("audit", if city.cover_up { format!("饰报待复核 · 第 {} 日", city.cover_due) }
        else if city.bribe { "有程仪待追查".into() }
        else { format!("巡河日程 · 第 {} 日", city.audit_day) });
    let open_cases = crate::story::CASES.iter().filter_map(|case| match story.state(case) {
        crate::story::Status::Open { due } => Some((due, case.title)),
        _ => None,
    });
    put("case", open_cases.min().map_or_else(|| "暂无待批县案".into(), |(due, title)|
        format!("{} · {}", title, crate::mechanism_links::time_label(due, true))));
    put("ending", city.ending.as_ref().map(|end| end.title.clone())
        .unwrap_or_else(|| format!("当前第 {}／100 日", city.day)));
    for id in ["medicine", "granary", "porridge", "buygrain", "report", "inspect",
        "canal", "dredge", "dike", "buyfascines", "relief", "tribute", "conscript", "relocate", "levy"]
    {
        let spec = crate::watch::spec(id);
        let (finish, status) = if city.ending.is_some() {
            (0, "本局已结".into())
        } else if let Some(job) = watch.active(spec.lane).filter(|job|
            matches!(job.work, crate::watch::Work::Order(ticket) if ticket.def.id == id)) {
            (job.due, format!("已在办，{}回报", crate::mechanism_links::time_label(job.due, false)))
        } else if let Err(reason) = city.can_order(id) {
            (0, reason.to_owned())
        } else {
            let done = watch.active(spec.lane).map_or(watch.time, |job| job.due) + spec.hours;
            let what = if watch.busy(spec.lane) { "需等班，最早" } else { "资源够，现在排班预计" };
            (done, format!("{what}{}办结", crate::mechanism_links::time_label(done, false)))
        };
        put(&format!("action-{id}"), format!("{finish}|{status}"));
        if can_dispatch && city.ending.is_none() && city.can_order(id).is_ok() && !watch.busy(spec.lane) {
            put(&format!("ready-{id}"), "true".into());
        }
    }
    for (id, task, lane) in [
        ("visit", crate::magistrate::Task::VisitShelter, Lane::Magistrate),
        ("queue", crate::magistrate::Task::SplitQueue, Lane::Office),
        ("reserve", crate::magistrate::Task::OpenReserve, Lane::Office),
    ] {
        let on_desk = watch.active(lane);
        let (finish, status) = if on_desk.is_some_and(|job| match job.work {
            crate::watch::Work::Personal(doing) | crate::watch::Work::FieldOrder(doing) => doing.action_id() == task.action_id(),
            _ => false,
        }) {
            let due = on_desk.unwrap().due;
            (due, format!("已在办，{}回报", crate::mechanism_links::time_label(due, false)))
        } else if let Some(reason) = desk.unavailable(task, city) {
            (0, reason.to_owned())
        } else if lane != Lane::Magistrate && city.ap == 0 {
            (0, "今日差令已用完".into())
        } else if city.ending.is_some() {
            (0, "本局已结".into())
        } else {
            let done = on_desk.map_or(watch.time, |job| job.due) + task.hours();
            let what = if on_desk.is_some() { "需等班，最早" } else { "条件已齐，预计" };
            (done, format!("{what}{}办结", crate::mechanism_links::time_label(done, false)))
        };
        put(&format!("action-{id}"), format!("{finish}|{status}"));
        if can_dispatch && city.ending.is_none() && desk.unavailable(task, city).is_none() && !watch.busy(lane)
            && (lane == Lane::Magistrate || city.ap > 0) {
            put(&format!("ready-{id}"), "true".into());
        }
    }
    let _ = panel.set_attribute("data-readings", &reading);
}
