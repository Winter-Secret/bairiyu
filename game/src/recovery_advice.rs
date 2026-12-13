//! Compare recovery options with the same dispatch prerequisites the game uses.
use super::{Action, Alert, order_name};
use super::politics::{Advice, Step, available_resources, quote_order};
use crate::accord::{Accords, KEPT_TRUST, SIDES};
use crate::game::{self, City, ORDERS, fmt_n};
use crate::magistrate::{Desk, Task};
use crate::mechanism_links::time_label;
use crate::story::{self, Status, Story};
use crate::watch::{self, Lane, Watch, Work};

struct Situation<'a> {
    city: &'a City,
    watch: &'a Watch,
    desk: &'a Desk,
    accords: &'a Accords,
    due: u32,
}

impl Situation<'_> {
    fn order(&self, id: &'static str, action: Action, effect: String) -> Step {
        let order = ORDERS.iter().find(|o| o.id == id).expect("recovery order");
        let bank = if let Action::Bank(bank) = action { Some(bank) } else { None };
        let q = quote_order(self.city, self.watch, id, bank, 0.0, self.due);
        let mut status = q.status;
        let mut safe = true;
        if !q.signed {
            let costs = [("银", self.city.order_silver(id), "两"), ("粮", order.grain, "石"), ("夫役", order.labor, "人")]
                .into_iter().filter(|(_, cost, _)| *cost > 0.0)
                .map(|(name, cost, unit)| format!("{name} {} {unit}", fmt_n(cost))).collect::<Vec<_>>();
            if !costs.is_empty() { status = format!("需{}。{status}", costs.join("、")); }
            if order.grain > 0.0 && self.city.grain >= order.grain
                && self.city.grain - order.grain < self.city.daily_grain_need()
            {
                safe = false;
                status.push_str("拨出后主仓可能发不够今夜口粮。");
            }
        }
        if id == "conscript" && self.city.polity.ultimatum.is_some_and(|u| u.kind == 1) {
            safe = false;
            status.push_str("再次征夫会重计现有劳役联呈的停征日数。");
        }
        if id == "granary" && self.city.polity.ultimatum.is_some_and(|u| u.kind == 0) {
            safe = false;
            status.push_str("现有士绅与商贾联呈要求停平粜，继续卖粮会重计停卖天数。");
        }
        let timely = q.finish.is_some_and(|finish| finish <= self.due);
        Step { title: order_name(id), status, effect, action: q.now.then_some(action),
            button: if timely { "查看拟批" } else { "查看后续拟批" }, urgent_safe: timely && safe }
    }

    fn field(&self, task: Task, effect: String) -> Step {
        let lane = watch::field_lane(task).unwrap_or(Lane::Magistrate);
        let pending = self.watch.active(lane);
        let in_progress = pending.is_some_and(|job| matches!(job.work, Work::FieldOrder(t) | Work::Personal(t) if t.action_id() == task.action_id() && t.bank() == task.bank()));
        if in_progress {
            let done = pending.unwrap().due;
            return Step { title: task.name(), status: format!("已交办，预计 {} 回报。{}", time_label(done, true), timing(done, self.due)),
                effect, action: None, button: "查看差务", urgent_safe: done <= self.due };
        }
        let mut quote = pending.map_or(self.watch.time, |job| job.due);
        if lane != Lane::Magistrate && self.city.ap == 0 { quote = quote.max(self.city.day * 24); }
        let immediate = quote == self.watch.time;
        let reason = self.desk.unavailable(task, self.city);
        let done = quote + task.hours();
        let cost = task.cost();
        let costs = [(-cost.silver, "两"), (-cost.grain, "石主仓粮"), (-cost.labor, "名夫役")].into_iter()
            .filter(|(n, _)| *n > 0.0).map(|(n, unit)| format!("{} {unit}", fmt_n(n))).collect::<Vec<_>>();
        let mut status = if costs.is_empty() { String::new() } else { format!("需{}。", costs.join("、")) };
        if let Some(reason) = reason { status.push_str(&format!("暂不能办，{reason}。")); }
        else if immediate { status.push_str(&format!("现在可办，预计 {} 回报。{}", time_label(done, true), timing(done, self.due))); }
        else { status.push_str(&format!("等回班或点卯后重查，最早 {} 回报。{}", time_label(done, true), timing(done, self.due))); }
        Step { title: task.name(), status, effect,
            action: (reason.is_none() && immediate).then_some(Action::Field(task)),
            button: if done <= self.due { "前往办理" } else { "查看后续差务" },
            urgent_safe: reason.is_none() && done <= self.due }
    }

    fn grain(&self) -> Vec<Step> {
        let (grain, silver, _) = game::relief_amount(self.city.court);
        vec![
            self.field(Task::OpenReserve, format!("主仓即补 {} 石；夜结仍按实存粮发放。", fmt_n(self.desk.reserve))),
            self.order("buygrain", Action::Order("buygrain", 2), "回船补主仓 2,200 石。".into()),
            self.order("relief", Action::Order("relief", 1),
                format!("若回报时朝誉仍在这一档，拨粮 {} 石、银 {} 两，朝誉扣 9。", fmt_n(grain), fmt_n(silver))),
        ]
    }

    fn market(&self) -> Vec<Step> {
        let city = self.city;
        let squeezed = city.fac("士绅") < 32.0 || city.fac("商贾") < 32.0;
        let price = (city.price * if squeezed { 0.96 } else { 0.90 }).max(0.22);
        let sale = self.order("granary", Action::Order("granary", 2),
            format!("按眼下米价 {:.2} → {price:.2}。{}",
                city.price, if city.midseason_relief { "市粮最多加五日周转，清除本轮断供计数。" } else { "影响本局米价。" }));
        let buy = if city.civic_pressure {
            let promise = self.accords.proposed(city, 2);
            let funded = self.accords.active[2].is_some();
            let finish = self.watch.active(Lane::Boat).map_or(self.watch.time, |job| job.due) + watch::spec("buygrain").hours;
            let in_transit = self.watch.active(Lane::Boat).filter(|job|
                matches!(job.work, Work::Order(ticket) if ticket.def.id == "buygrain"));
            let with_cargo = in_transit.map_or(finish, |job| job.due) <= promise.due * 24;
            let grain = "官米回船补主仓 2,200 石；商约内办完，最多再给粮铺 3.5 日周转并压价。";
            if funded && with_cargo {
                self.order("buygrain", Action::Order("buygrain", 2), grain.into())
            } else if !funded && self.accords.unavailable(city, 2).is_none() && with_cargo
                && (in_transit.is_some() || (city.silver + 260.0 >= city.buy_cost() && city.ap > 0))
            {
                let done = in_transit.map_or(finish, |job| job.due);
                Step { title: "与粮行议搭船米", status: format!("钱掌柜立约先垫 260 两。按船期最早 {} 回报。{}", time_label(done, true), timing(done, self.due)),
                    effect: grain.into(), action: (done <= self.due).then_some(Action::Council(2)), button: "找钱掌柜议约",
                    urgent_safe: done <= self.due }
            } else {
                self.order("buygrain", Action::Order("buygrain", 2), "这趟官米回主仓。粮行约不能随本趟兑现时，铺面仍须另补。".into())
            }
        } else {
            self.order("buygrain", Action::Order("buygrain", 2), "官米回主仓，米价可能上浮。".into())
        };
        vec![sale, buy, self.order("porridge", Action::Order("porridge", 2),
            "供食三日，可缓聚众及困顿；粥棚会添疫势，粮铺仍须补货。".into())]
    }

    fn clinic(&self) -> Vec<Step> {
        let treated = self.city.clinic_waiting.min(game::CLINIC_EXTRA_CARE);
        let reduction = self.city.plague.min(20.0);
        let effect = if self.city.midseason_relief {
            format!("按眼下候诊可加诊 {treated} 人，疫势减约 {reduction:.1} 点。")
        } else { format!("按眼下疫势约减 {reduction:.1} 点。") };
        let mut steps = vec![self.order("medicine", Action::Order("medicine", 2), effect)];
        if self.city.livelihood_watch || self.city.midseason_relief {
            let queue = Task::SplitQueue;
            if self.desk.unavailable(queue, self.city) == Some("先走访粥棚") {
                let visit = Task::VisitShelter;
                let mut step = self.field(visit, "问清棚户还缺什么；若走访证实需要分棚，再调差房减少三夜新增病家。".into());
                let office = self.watch.active(Lane::Office).map_or(self.watch.time, |job| job.due);
                let starts = (self.watch.time + visit.hours()).max(office)
                    .max(if self.city.ap == 0 { self.city.day * 24 } else { 0 });
                if step.urgent_safe && step.action.is_some() {
                    if self.city.labor < queue.crew() {
                        step.effect.push_str("分棚还需 8 人，当前人手不足。");
                        step.urgent_safe = false;
                    } else {
                        let done = starts + queue.hours();
                        step.effect.push_str(&format!("分棚最早 {} 回报。{}", time_label(done, true), timing(done, self.due)));
                        step.urgent_safe = done <= self.due;
                    }
                }
                steps.push(step);
            } else {
                steps.push(self.field(queue, "分棚先减疫势 3 点，之后三夜少添受积水、湿冷或拥挤影响的病家。".into()));
            }
        }
        if self.city.grain < self.city.daily_grain_need() {
            steps.extend(self.grain());
        } else if self.city.civic_pressure && self.city.market_hardship(self.city.price, self.city.market_stock) >= 0.65 {
            steps.extend(self.market());
        }
        steps
    }

    fn river(&self, bank: usize) -> Vec<Step> {
        if self.city.breach > 0 && self.city.mouth < 3 && self.city.breach_sec == bank {
            let (bundles, silver, crew, hours) = self.city.mouth_quote();
            let note = if !self.city.river_decided { "先批河势来报，再能派人作业。".into() }
                else if self.city.mouth == 1 { "这道挂缆已经完成，先巡堤验漏。".into() }
                else if let Some(job) = self.watch.active(Lane::Dike).filter(|job| matches!(job.work, Work::Mouth(..))) {
                    format!("口门已在施工，预计 {} 回报。", time_label(job.due, true))
                } else if self.city.mouth_rough() { "水已贴堤肩，强行施工可能失料。先退水，再核对工期。".into() }
                else { format!("当前工序需 {bundles} 垛、{} 两、{crew:.0} 人和 {hours} 小时。{}",
                    fmt_n(silver), self.city.mouth_cost().err().unwrap_or("班房空出后可交办。")) };
            return vec![
                Step { title: "查看合龙工序", status: note, effect: "先挂缆，再巡堤验漏，最后压实。合龙可减三点积水。".into(),
                    action: Some(Action::Mouth), button: "到口门工序", urgent_safe: false },
                self.order("canal", Action::Order("canal", 0), format!("按眼下工况退水约 {:.1} 尺，帮助降低冲缆风险。", self.city.canal_drop(self.city.strategy) * 10.0)),
                self.order("inspect", Action::Order("inspect", 0), "挂缆后巡堤可验漏。平时可减浸透和暗患。".into()),
                self.order("buyfascines", Action::Order("buyfascines", 0), "渡船回报补三垛工料。".into()),
            ];
        }
        let clearance = |id| self.city.river_order_clearance(id, bank) * 10.0;
        vec![
            self.order("inspect", Action::Order("inspect", 0), format!("四段暗患乘 0.25。{}折算余量可多约 {:.1} 尺。", game::SEC_NAMES[bank], clearance("inspect"))),
            self.order("dike", Action::Bank(bank), format!("{}按当前堤况保守试算，余量约多 {:.1} 尺。新土仍要防渗。", game::SEC_NAMES[bank], clearance("dike"))),
            self.order("canal", Action::Order("canal", 0), format!("降低全线水位，约退 {:.1} 尺。疫势 +2，米价上浮。", clearance("canal"))),
            self.order("dredge", Action::Order("dredge", 0), format!("全线退水，旧堤也会略降。按眼下工况，{}净余量约多 {:.1} 尺。", game::SEC_NAMES[bank], clearance("dredge"))),
            self.order("relocate", Action::Order("relocate", 0), "及时把人送到高处，可减少之后决口带来的伤亡。".into()),
        ]
    }
}

fn timing(done: u32, due: u32) -> &'static str {
    if done <= due { "工期赶得上。" } else { "赶不上这轮，仍可安排后续处置。" }
}

fn en_route(name: &'static str, status: String, effect: String, action: Action, label: &'static str) -> Step {
    Step { title: name, status, effect, action: Some(action), button: label, urgent_safe: false }
}

pub fn plan(
    node: &str, alert: Option<&Alert>, city: &City, watch: &Watch, desk: &Desk, accords: &Accords, story: &Story,
) -> Option<Advice> {
    let mut due = alert.map_or(city.day * 24, |a| a.due);
    let key = alert.map_or("", |a| a.key.as_str());
    let mut s = Situation { city, watch, desk, accords, due };
    let mut context = String::new();
    let steps = match node {
        "margin" | "wet" | "seep" | "head" | "patrol" | "height" | "water" | "diversion" | "mouth" | "breach" | "bundles" => {
            let bank = if matches!(node, "mouth" | "breach" | "bundles") && city.breach > 0 && city.mouth < 3 {
                city.breach_sec
            } else { key.strip_prefix("bank-").and_then(|id| id.parse().ok()).unwrap_or_else(|| city.critical_bank()) };
            if due <= watch.time && city.breach > 0 && city.mouth < 3 {
                context.push_str("口门仍在进水，以下按下一轮夜结比较工期。能否安全施工仍看届时迎水。");
                due = city.day * 24;
                s.due = due;
            } else {
                context.push_str(&format!("以下按{}现有余量 {:+.1} 尺试算。水头继续到达时，效果会变化。", game::SEC_NAMES[bank], city.bank_clearance(bank) * 10.0));
            }
            let mut steps = s.river(bank);
            if key == "river-strategy" {
                let choices = ["canal", "dredge", "relocate"].map(order_name);
                steps.sort_by_key(|step| choices.iter().position(|name| *name == step.title).unwrap_or(choices.len()));
            }
            steps
        }
        "report" => {
            context.push_str("塘报可把估计的涨水时点核准。无报告时仍可按最紧的预估排班。");
            vec![s.order("report", Action::Order("report", 1), "回报后核对洪峰何时起涨，重新比较各段工期。".into())]
        }
        "grain" | "rations" | "reserve" => {
            context.push_str("优先补主仓口粮；货船和赈项到账前，主仓仍按实存发粮。");
            s.grain()
        }
        "stock" | "shortage" | "crowd" | "price" | "porridge" => {
            if city.midseason_relief { context.push_str(&format!("粮铺尚可周转 {:.1} 日。", city.market_stock)); }
            context.push_str(&format!("米价 {:.2} 两／石。平粜和赈粥都需先留主仓口粮。", city.price));
            s.market()
        }
        "clinic" | "plague" | "shelter" | "population" | "morale" | "flood" => {
            context.push_str(&format!("当前待诊 {} 人、疫势 {:.1}、民心 {:.1}。先分清候诊积压与新增病家。已经发生的伤亡写入结报。", city.clinic_waiting, city.plague, city.morale));
            let mut steps = s.clinic();
            if matches!(node, "morale" | "population" | "shelter") {
                steps.push(s.order("porridge", Action::Order("porridge", 2),
                    format!("按眼下棚户关系，民心 +{}，提供三日赈粥；同时会添疫势。",
                        if city.fac("流民") < 30.0 { 5 } else { 11 })));
                if city.breach == 0 && node != "morale" {
                    steps.push(s.order("relocate", Action::Order("relocate", 0), "将人先安置在高处，减轻今后决口的伤亡。棚区拥挤时另查病坊。".into()));
                }
            }
            if node == "flood" && city.breach > 0 && city.mouth < 3 {
                steps.insert(0, en_route("处理积水来路", "口门仍未合龙。".into(),
                    "合龙可使积水减三点，减少粮路和病坊的持续压力。".into(), Action::Mouth, "查看口门"));
            }
            steps
        }
        "tax" | "silver" => {
            let tax = super::projected_tax(city, watch, desk, accords);
            context.push_str(&tax.note(true));
            if let Some((cause, _)) = tax.main_loss() {
                match cause {
                    "街市积水" if city.breach > 0 && city.mouth < 3 => {
                        context.push_str("压水后按口门工序合龙，可减少今后的积水折税。");
                    }
                    "粮行罢市" => context.push_str(&format!("罢市至第 {} 日。县库先按折后实收留工程银。", city.polity.market_closed)),
                    _ => {}
                }
            }
            let mut steps = match tax.main_loss().map(|(name, _)| name) {
                Some("疫势波及市面") => s.clinic(),
                Some("米贵缺货") => s.market(),
                Some("粮行离心" | "粮行罢市") => vec![en_route("先查粮行诉求", "罢市与粮行信任都会影响实收。".into(),
                    "通融、履约或回批来呈各有代价，查清当前诉求后再选。".into(), Action::Council(2), "到五方议事")],
                Some("街市积水") if city.breach > 0 && city.mouth < 3 =>
                    vec![en_route("处理城内积水", "先核口门和来水。".into(), "合龙减三点积水。".into(), Action::Mouth, "打开口门工序")],
                _ => Vec::new(),
            };
            let (silver, grain) = city.next_levy_yield();
            steps.push(s.order("levy", Action::Order("levy", 1),
                format!("按眼下关系约筹银 {} 两、粮 {} 石，士绅信任下降 12。", fmt_n(silver), fmt_n(grain))));
            if let Some(relief) = s.grain().pop() { steps.push(relief); }
            steps
        }
        "court" | "audit" | "tribute" => {
            context.push_str(&format!("当前朝誉 {:.0}；至少 45 才能请赈，低于 15 会提前罢官。若有未销案的饰报，眼下先保险段。", city.court));
            let mut steps = vec![s.order("tribute", Action::Order("tribute", 1),
                format!("办结可回补 {:.0} 点朝誉，落签耗粮 900 石、民心减 3。", city.tribute_court_gain()))];
            if city.neighbors.pending() > 0 {
                steps.push(en_route("办成邻县来函", format!("邻县簿尚有 {} 封待覆。", city.neighbors.pending()),
                    "在来函里比较全应、半应的工期与朝誉回补。".into(), Action::Neighbor, "查看邻县簿"));
            }
            if node == "audit" { steps.insert(0, s.order("inspect", Action::Order("inspect", 0),
                "减少险脚渗漏，降低饰报待核期间再出决口的风险。".into())); }
            steps
        }
        "labor" => {
            let returns: f64 = watch.jobs.iter().filter(|job| job.due <= due && job.returns_crew_at(job.due))
                .map(|job| job.work.crew()).sum();
            if returns > 0.0 { context.push_str(&format!("检查前有 {:.0} 人预计在已排差务回报时归队。", returns)); }
            if story.arrears() { context.push_str("若次晨仍少人，先查县案中欠付的工钱或船脚。"); }
            let mut steps = Vec::new();
            if city.favor_of("农户") > 0 {
                steps.push(en_route("请王里正通融", format!("农户有 {} 份人情可用。", city.favor_of("农户")),
                    "立即增调 35 人，农户信任减 3。".into(), Action::Council(1), "找王里正调人"));
            }
            steps.push(s.order("conscript", Action::Order("conscript", 1),
                format!("按现值办成预计添 {} 人，农户信任 −8。征夫会重计停征日数。", city.conscript_yield())));
            steps
        }
        "coalition" => {
            let u = city.polity.ultimatum?;
            due = u.due * 24;
            s.due = due;
            match u.kind {
                0 => {
                    let price = (city.price * if city.midseason_relief { 1.02 } else { 1.06 }).min(1.4);
                    let pending = watch.jobs.iter().filter_map(|job| match job.work {
                        Work::Order(ticket) if ticket.def.id == "granary" && job.due <= due => Some((job.due - 1) / 24 + 1),
                        _ => None,
                    }).fold(city.last_granary, u32::max);
                    context.push_str(&format!("停平粜最早第 {} 日满三日。到期须米价至少 0.38，现为 {:.2}。若三日期满晚于答复日，停卖条件来不及。", pending + 3, city.price));
                    vec![s.order("buygrain", Action::Order("buygrain", 2),
                        format!("若其余条件不动，单次购粮办结米价约 {:.2} → {price:.2}。回补主仓 2,200 石。", city.price))]
                }
                1 => {
                    context.push_str(&city.ultimatum_progress().unwrap_or_default());
                    vec![en_route("查看农户与河工来报", "当夜留够现有班次，停征满三日。".into(), "农户人情仍可用于调人。".into(),
                        Action::Council(1), "找王里正")]
                }
                _ => {
                    context.push_str(&city.ultimatum_progress().unwrap_or_default());
                    vec![s.order("porridge", Action::Order("porridge", 2), "办成开粥即可应上本轮要求，安抚等粮的棚户。".into()),
                        s.order("granary", Action::Order("granary", 2), "办成平粜也可应上本轮要求，须先查主仓余粮。".into())]
                }
            }
        }
        "accord" => {
            let preferred = key.strip_prefix("accord-").and_then(|i| i.parse::<usize>().ok());
            let (side, promise) = accords.active.iter().enumerate().filter_map(|(side, p)| p.map(|p| (side, p)))
                .filter(|(side, _)| preferred.is_none_or(|i| i == *side)).min_by_key(|(_, p)| p.due)?;
            due = promise.due * 24;
            s.due = due;
            context.push_str(&format!("{}约须在第 {} 日夜结前办成。", SIDES[side].name, promise.due));
            let outcome = format!("按期办成，销约再加信任 {:.0} 点。", KEPT_TRUST);
            match side {
                0 => vec![s.order("granary", Action::Order("granary", 2), outcome)],
                1 => vec![s.order("inspect", Action::Order("inspect", 0), outcome.clone()),
                    s.field(Task::Survey(promise.bank), outcome)],
                2 => vec![s.order("buygrain", Action::Order("buygrain", 2), outcome.clone()),
                    s.order("buyfascines", Action::Order("buyfascines", 0), outcome)],
                3 => vec![s.order("porridge", Action::Order("porridge", 2), outcome.clone()),
                    s.field(Task::ServePorridge, outcome)],
                _ => vec![s.order("dike", Action::Bank(promise.bank), outcome.clone()),
                    s.field(Task::Brace(promise.bank), outcome)],
            }
        }
        "neighbors" => {
            let preferred = key.strip_prefix("neighbor-").and_then(|i| i.parse::<usize>().ok());
            let (i, ask) = city.neighbors.list.iter().enumerate().filter_map(|(i, n)| n.ask.map(|a| (i, a)))
                .filter(|(i, _)| preferred.is_none_or(|target| *i == target)).min_by_key(|(_, a)| a.due)?;
            due = ask.due.saturating_sub(1) * 24;
            context.push_str(&format!("{}须在 {} 前复函。先发回信可应上期限，差事办结后才收到实际回报。",
                crate::neighbors::county_word(i), time_label(due, true)));
            if ask.kind == crate::neighbors::AskKind::Complaint {
                vec![en_route("看邻县责问", "当面答话。".into(), "比较付银申辩和认责所改的朝誉及往来。".into(), Action::Neighbor, "打开邻县簿")]
            } else {
                let steps = [false, true].into_iter().map(|half| {
                    let aid = crate::neighbors::Aid::new(city, i, ask.kind, half);
                    let when = aid.work().map_or("回函即办结。".into(), |(lane, hours, _)|
                        format!("{} {} 小时，若现在发出，{} 回报。", lane.word(), hours, time_label(watch.time + hours, true)));
                    let status = crate::neighbors::lack(city, watch, i, half)
                        .map_or_else(|| format!("现在可以复函。{when}"), |why| format!("暂不能应承，{why}。"));
                    let effect = if let Some(option) = city.neighbors.historical.then(|| crate::neighbor_cases::choice(ask.kind, half)).flatten() {
                        format!("银 {} 两、粮 {} 石、夫役 {} 人、料 {} 垛。{}", option.silver, option.grain, option.crew, option.bundles, option.effect)
                    } else if half { crate::neighbors::half_text(ask.kind).unwrap_or("这封函没有半应选项。").into() } else { crate::neighbors::full_text(ask.kind).into() };
                    en_route(if half { "有限协助" } else { "全应来函" }, status, effect, Action::Neighbor, "到邻县簿复函")
                });
                steps.collect()
            }
        }
        "case" => {
            let preferred = key.strip_prefix("case-").and_then(|i| i.parse::<usize>().ok());
            let (case, end) = story::CASES.iter().filter_map(|case| match story.state(case) {
                Status::Open { due } if preferred.is_none_or(|id| case.id == id) => Some((case, due)),
                _ => None,
            }).min_by_key(|(_, due)| *due)?;
            due = end;
            context.push_str(&format!("《{}》须在 {} 前办完。{}", case.title, time_label(due, true), super::case_consequence(case)));
            case.options.iter().enumerate().map(|(i, order)| {
                let status = story.lack(case, i, city, watch).map_or_else(
                    || format!("目前可交办，预计 {} 回报。", time_label(watch.time + story.duration(case, order), true)),
                    |why| format!("暂不能这样办，{why}。"));
                en_route(order.label, status, format!("用银 {} 两、粮 {} 石、夫役 {} 人。{}", story.silver(case, order), order.grain, order.crew, order.receipt),
                    Action::Case(case.id, case.place as usize), "打开县案比选项")
            }).collect()
        }
        "factions" => {
            let side = match key {
                "river-crew-trust" => 4, "merchant-trust" | "opening-council" => 2,
                _ => city.factions.iter().position(|f| f.name == city.angry().name).unwrap_or(0),
            };
            let name = SIDES[side].name;
            context.push_str(&format!("{name}信任 {:.1}。以下先算差务本身的变化，若在期内销约再计履约。", city.fac(name)));
            let actions: &[(&str, Action)] = match side {
                0 => &[("tribute", Action::Order("tribute", 1))],
                1 => &[("inspect", Action::Order("inspect", 0)), ("granary", Action::Order("granary", 2))],
                2 => &[("buygrain", Action::Order("buygrain", 2))],
                3 => &[("porridge", Action::Order("porridge", 2)), ("medicine", Action::Order("medicine", 2))],
                _ => &[("inspect", Action::Order("inspect", 0)), ("dike", Action::Bank(city.critical_bank()))],
            };
            let mut steps = actions.iter().map(|&(id, action)| {
                let change = ORDERS.iter().find(|o| o.id == id).and_then(|o|
                    o.fac.iter().find(|(group, _)| *group == name)).map_or(0.0, |(_, delta)| *delta);
                s.order(id, action, format!("{name}信任办结时 {:+.1}。", (city.fac(name) + change).clamp(0.0, 100.0) - city.fac(name)))
            }).collect::<Vec<_>>();
            steps.push(en_route("去五方议事", accords.unavailable(city, side).map_or("此方可议约。", |why| why).into(),
                format!("按期履约可多回 {:.0} 点信任。", KEPT_TRUST), Action::Council(side), "找这一方议事"));
            steps
        }
        "gate" => {
            if city.day > 12 || city.day == 12 && watch.hour() >= 21 {
                context.push_str("南门接应的时限已过。若街巷进水，先核粮铺与疫势，并收治病家。");
                s.clinic()
            } else {
                due = 11 * 24 + if city.day < 12 || watch.hour() < crate::gate::OPEN { crate::gate::OPEN } else { 21 };
                context.push_str("第 12 日先运砖再接人。20 时未封门会进水，21 时接应水路断。");
                let status = alert.map_or_else(|| "查看当前备砖进度和剩余时辰。".into(), |a| a.detail.clone());
                vec![en_route("查看转砖和船班", status,
                    "白天转砖办成会少用一小时；夜里可同时派人到北坡。".into(), Action::Gate, "去看南门抢险")]
            }
        }
        _ => return None,
    };
    let details = if due <= watch.time {
        format!("当前可调 {} 人、主仓 {} 石、库银 {} 两。危险已到眼下，仍可降低后续损失。", fmt_n(city.labor), fmt_n(city.grain), fmt_n(city.silver))
    } else { available_resources(city, due, watch) };
    Some(Advice { due, summary: format!("{details}{context}"), steps })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grain_advice_distinguishes_timely_reserve_from_a_late_boat() {
        let mut city = City::new(42);
        city.day = 12;
        city.grain = 100.0;
        let mut watch = Watch::new();
        watch.time = 12 * 24 - 1;
        let mut desk = Desk::default();
        desk.reserve = 300.0;
        let advice = plan("grain", None, &city, &watch, &desk, &Accords::default(), &Story::default()).unwrap();
        assert!(matches!(advice.recommended().unwrap().action, Some(Action::Field(Task::OpenReserve))));
        assert!(advice.steps[0].effect.contains("300 石"));
        assert!(advice.steps[1].status.contains("赶不上"));
    }

    #[test]
    fn market_advice_warns_against_using_tonights_rations_to_sell_in_the_market() {
        let mut city = City::new(42);
        city.day = 20;
        city.grain = 1410.0;
        let mut watch = Watch::new();
        watch.time = 19 * 24 + 10;
        let advice = plan("stock", None, &city, &watch, &Desk::default(), &Accords::default(), &Story::default()).unwrap();
        assert!(advice.steps[0].status.contains("发不够今夜口粮"));
        assert!(!advice.steps[0].urgent_safe);
        assert!(advice.steps.iter().any(|step| step.effect.contains("搭船") || step.effect.contains("粮铺")));
    }

    #[test]
    fn recovery_for_a_bank_does_not_mistake_work_on_a_different_bank_for_its_own() {
        let mut city = City::new(42);
        let mut watch = Watch::new();
        let ticket = city.issue_order("dike", Some(1)).unwrap();
        watch.issue(Lane::Dike, 5, Work::Order(ticket));
        let alert = Alert { key: "bank-2".into(), topic: "堤防", title: String::new(),
            detail: String::new(), action: Action::Bank(2), due: watch.time + 2, urgent: true };
        let advice = plan("margin", Some(&alert), &city, &watch, &Desk::default(), &Accords::default(), &Story::default()).unwrap();
        assert!(advice.steps[1].effect.contains("东堤"));
        assert!(!advice.steps[1].status.contains("已发差"));
        assert!(advice.steps[1].status.contains("赶不上"));
    }
}
