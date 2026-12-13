//! 百日水灾：黄河城主的百日汛情。

mod accord;
mod accounts;
mod archives;
mod cast;
mod county_ui;
mod events;
mod folio;
mod game;
mod gate;
mod magistrate;
mod mechanism_links;
mod neighbor_cases;
mod neighbors;
mod petitions;
mod progress;
mod risk;
mod scene;
mod story;
mod scene_briefs;
mod ui;
mod verification;
mod watch;
#[cfg(test)]
mod interface_tests;
#[cfg(feature = "campaign-playtest")]
mod campaign_playtest;

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlCanvasElement;

use accord::{Accords, SIDES};
use accounts::{Accounts, Funds, Posting};
use events::EventDef;
use game::{City, Kind, Msg};
use magistrate::{Desk, Task};
use scene::{Scene, Uniforms};
use story::{Status, Story};
use ui::DeskIntro;
use watch::{Lane, Watch, Work};

#[wasm_bindgen(module = "/assets/art/atmosphere.js")]
extern "C" {
    #[wasm_bindgen(js_name = paintWorld)]
    fn paint_world(
        time: f32, from: f32, to: f32, transition: f32, rain: f32, water: f32,
        night: f32, flash: f32, boat: f32, shake: f32, flooded: f64, shift: f32, breach: f32, run: u32,
    ) -> bool;
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Phase {
    Intro,
    Plan,
    Event,
    Gate,
    Over,
}

/// 「到任头七日」里只能由界面记下的事：开过议事、买过塘报、抬过高仓。
#[derive(Default, Clone, Copy)]
struct Lead {
    dike: bool,
    council: bool,
    report: bool,
    store: bool,
}


struct App {
    canvas: HtmlCanvasElement,
    device: wgpu::Device,
    queue: wgpu::Queue,
    scene: Scene,
    t: f32,
    last_ms: f64,
    city: City,
    seed: u32,
    log: Vec<(u32, Msg)>,
    receipts: Vec<folio::Receipt>,
    detail_receipts: Vec<usize>,
    accounts: Accounts,
    latest_receipt: Option<usize>,
    journal: Option<progress::Journal>,
    saved_raw: Option<String>,
    written_entries: Option<usize>,
    replaying: bool,
    fired: Vec<&'static str>,
    pending: Option<&'static EventDef>,
    phase: Phase,
    draft: Option<ui::Draft>,
    verification_draft: Option<ui::Draft>,
    proof_trial: Option<verification::Trial>,
    council: Option<usize>,
    neighbors_open: bool,
    dirty: bool,
    vis_rain: f32,
    vis_water: f32,
    flash: f32,
    breach_fx: f32,
    shake: f32,
    caption_until: f64,
    ev_at: f64,
    watch: Watch,
    desk: Desk,
    desk_intro: DeskIntro,
    field_first: bool,
    lead: Lead,
    accords: Accords,
    story: Story,
    running: bool,
    pace: f64,
    vis_light: f32,
    vis_boat: f32,
    vis_oar: f32,
    scene_from: f32,
    scene_to: f32,
    scene_t: f32,
    manual_scene: Option<u8>,
    tut: Option<usize>,
    gate: Option<gate::Operation>,
    gate_ready: bool,
    ev_step: usize,
    ev_known: Vec<&'static str>,
    cast_seen: Vec<&'static str>,
    /// 一局之内已经提醒过的师爷话，避免反复打断。
    tips: Vec<&'static str>,
}

impl App {
    fn frame(&mut self, dt: f32, now: f64) {
        self.t += dt;
        if self.running && matches!(self.phase, Phase::Plan | Phase::Gate) && now >= self.pace {
            self.pace = now + 850.0;
            self.step_hour(now);
            self.save_campaign();
        }
        let h = self.watch.hour() as f32;
        let light = (((h - 12.0) * std::f32::consts::PI / 12.0).cos() * 1.15 + 0.22).clamp(0.0, 1.0);
        self.vis_light += (light - self.vis_light) * (dt * 1.6).min(1.0);
        // 换景的淡入要快：后台标签页里 rAF 会被节流，慢淡入会把两个场景糊在一处。
        self.scene_t = (self.scene_t + dt * 6.0).min(1.0);
        let boat = self.watch.active(Lane::Boat);
        let goal = boat.map_or(0.0, |j| j.progress(self.watch.time));
        self.vis_boat += (goal - self.vis_boat) * (dt * 3.3).min(1.0);
        self.vis_oar += ((if boat.is_some() { 1.0 } else { 0.0 }) - self.vis_oar) * (dt * 2.2).min(1.0);

        // 画面随状态缓慢变化：雨势、水位。
        let target_rain = self.city.rain as f32;
        self.vis_rain += (target_rain - self.vis_rain) * (dt * 1.4).min(1.0);
        let target_water = (self.city.water / self.city.dike) as f32;
        self.vis_water += (target_water - self.vis_water) * (dt * 2.2).min(1.0);

        if self.city.rain > 0.6 && (self.t * 0.19).sin() > 0.9997 {
            self.flash = 1.0;
        }
        self.flash = (self.flash - dt * 2.6).max(0.0);
        self.breach_fx = (self.breach_fx - dt * 0.55).max(0.0);
        self.shake = (self.shake - dt * 1.7).max(0.0);

        let ratio = web_sys::window().unwrap().device_pixel_ratio() as f32;
        let w = (self.canvas.client_width() as f32 * ratio).max(1.0);
        let h = (self.canvas.client_height() as f32 * ratio).max(1.0);
        let u = Uniforms {
            r: [w, h, self.t, self.vis_water],
            a: [self.vis_rain, self.flash, self.breach_fx, (self.city.plague / 100.0) as f32],
            b: [
                (self.city.morale / 100.0) as f32,
                self.city.river_shift as f32,
                if self.city.breach > 0 {
                    (self.city.breach_sec as f32 + 1.0) / 4.0
                } else {
                    0.0
                },
                self.shake * self.shake,
            ],
            c: [self.vis_light, self.vis_boat, self.vis_oar, 0.0],
            d: [self.scene_from, self.scene_to, self.scene_t, 1.0 - self.vis_light],
        };
        let boat_progress = if boat.is_some() { self.vis_boat.max(0.015) } else { 0.0 };
        if !paint_world(
            self.t, self.scene_from, self.scene_to, self.scene_t, self.vis_rain, self.vis_water,
            1.0 - self.vis_light, self.flash, boat_progress, self.shake, self.city.flood,
            self.city.river_shift as f32, self.breach_fx, self.seed,
        ) {
            self.scene.draw(&self.canvas, &self.device, &self.queue, u);
        }

        if self.dirty {
            self.dirty = false;
            ui::render(
                &self.city, &self.watch, &self.log, self.phase == Phase::Plan, self.scene_to as u8,
                self.draft, self.running, &self.accords, self.council, self.neighbors_open, &self.desk,
            );
            ui::render_personal(
                &self.desk, &self.city, &self.watch, self.scene_to as u8,
                self.phase == Phase::Plan,
                if self.council.is_some() { Some("请先结束议事") }
                else if self.draft.is_some() { Some("先处理拟批") }
                else if self.neighbors_open { Some("请先合上邻县簿") } else { None },
            );
            let mut lead = [false; ui::LEAD_LEN];
            for (i, flag) in lead.iter_mut().enumerate() { *flag = self.lead_done(i); }
            ui::lead(&lead, &self.watch, &self.city, &self.desk);
            ui::render_accounts(&self.city, &self.watch, &self.desk, &self.accords, &self.accounts);
            verification::render_numbers(&self.city);
            let guiding = self.phase == Phase::Plan && self.draft.is_none()
                && self.council.is_none() && !self.neighbors_open;
            verification::render_mechanisms(&self.city, &self.watch, &self.desk, &self.accounts, &self.accords, &self.story,
                self.phase != Phase::Intro, guiding, self.gate_ready);
            if let Some(proof) = &self.proof_trial {
                proof.render(&self.city, self.phase == Phase::Plan && self.council.is_none() && !self.neighbors_open, self.draft.is_some());
            }
            ui::render_risks(&self.city, &self.watch, &self.desk, &self.accords, &self.story, &self.receipts, self.gate_ready,
                guiding && !self.guides_first_case());
            let can_review = guiding && self.strategy_ready();
            ui::show("strategy-launch", can_review);
            ui::desk_intro_layout(self.desk_intro);
            if !ui::arrival_guide(&self.watch, &self.story, guiding && self.guides_first_case(), self.field_first) {
                if !guiding || !ui::desk_intro_note(self.desk_intro) {
                    ui::show("field-guide", false);
                    if can_review && self.tips.contains(&"first-case-receipt") && self.city.day <= 3 {
                        ui::strategy_prompt();
                    }
                }
            }
            ui::render_gate_prep(&self.city, &self.watch, self.gate_ready, self.phase == Phase::Plan);
            county_ui::render(&self.story, &self.watch, self.scene_to as u8, self.phase == Phase::Plan);
            if let Some(op) = &self.gate {
                ui::render_gate(op, &self.city, &self.watch, self.running);
            }
        }
        if self.caption_until > 0.0 && now > self.caption_until {
            self.caption_until = 0.0;
            ui::clear_caption();
        }
    }

    fn say(&mut self, m: Msg) {
        self.say_with_changes(m, Vec::new());
    }

    fn say_with_changes(&mut self, m: Msg, changes: Vec<(&'static str, String)>) {
        if let Some(trial) = &mut self.proof_trial {
            trial.note_report(&m, &self.city, self.watch.time);
        }
        if m.bulletin.is_some_and(|(_, title)| matches!(title, "两方联呈"
            | "粮价预警" | "市粮断供" | "米行聚众" | "病坊人多" | "病坊积压" | "病坊延误")) {
            self.running = false;
        }
        let receipt = folio::Receipt::bulletin(&m, self.watch.time).map(|mut receipt| {
            receipt.changes = changes;
            self.file(receipt)
        });
        if let Some(posting) = m.posting {
            self.accounts.record(self.watch.time, posting, &m.text, receipt);
        }
        self.log.push((self.watch.time, m));
        if self.log.len() > 80 {
            self.log.remove(0);
        }
    }

    fn funds(&self) -> Funds { Funds::take(&self.city, self.desk.reserve) }

    fn account_change(&mut self, title: &'static str, before: Funds, note: &str, receipt: Option<usize>) {
        let funds = before.change(self.funds());
        self.accounts.record(self.watch.time, Posting { title, funds, unusual: false }, note, receipt);
    }

    fn file(&mut self, receipt: folio::Receipt) -> usize {
        let index = self.receipts.len();
        self.receipts.push(receipt);
        self.mark_receipt(index);
        index
    }

    fn file_detail(&mut self, receipt: folio::Receipt) -> usize {
        self.detail_receipts.push(self.receipts.len());
        self.file(receipt)
    }

    fn journal_receipt(&self, index: usize) -> Option<usize> {
        // Stop retrospective UI records from changing the signature of an existing save.
        self.detail_receipts.binary_search(&index).err().map(|before| index - before)
    }

    fn mark_receipt(&mut self, index: usize) {
        self.latest_receipt = Some(index);
        let receipt = &self.receipts[index];
        let title = receipt.title;
        let mut headline: Vec<_> = receipt.changes.iter().filter(|(name, _)| !matches!(*name, "夫役" | "可发差令"))
            .collect();
        headline.sort_by_key(|(name, _)| match *name {
            "塘报有效" | "堵口进度" | "运砖船程" | "南门" | "河势处置" | "河工守夜"
            | "分棚缓增候诊" | "赈粥救急" | "市粮周转" | "待诊" | "高仓粮" => 0,
            _ if name.ends_with("信任") || name.ends_with("浸透") => 2,
            _ => 1,
        });
        let detail = headline.into_iter().take(2).map(|(name, value)| format!("{name} {value}"))
            .collect::<Vec<_>>().join(" · ");
        let caption = if receipt.status == "在办" || receipt.status == "已交办" { "已发差" } else { "最新回报" };
        ui::set_text("folio-latest-title", &format!("{caption} · {title}"));
        ui::set_text("folio-latest-result", &detail);
        ui::show("folio-latest", true);
        if let Some(button) = ui::el("folio-latest") {
            let _ = button.set_attribute("title", &format!("最新回执 · {title}"));
            let _ = button.set_attribute("data-record", &format!("{index}-{}-{}", receipt.time, receipt.status));
        }
    }

    fn conclude_receipt(&mut self, mut receipt: folio::Receipt, linked: Option<usize>) {
        if let Some(index) = linked {
            if let Some(in_progress) = self.receipts.get_mut(index) {
                receipt.dispatched = Some((in_progress.time, std::mem::take(&mut in_progress.changes)));
                *in_progress = receipt;
                self.mark_receipt(index);
                return;
            }
        }
        self.file(receipt);
    }

    /// 回覆邻封：全应、半应、申辩、认了、辞，都留一张回执。
    fn neighbor_answer(&mut self, i: usize, decision: &'static str) {
        let Some(neighbor) = self.city.neighbors.list.get(i) else { return; };
        let Some(ask) = neighbor.ask else { return; };
        let relation = neighbor.relation;
        let before = folio::Snapshot::take(&self.city);
        let result = match decision {
            "全应" | "半应" => neighbors::send(&mut self.city, &mut self.watch, i, decision == "半应"),
            "申辩" => neighbors::argue(&mut self.city, i).map(|m| (m, None)),
            "认了" if ask.kind == neighbors::AskKind::Complaint => Ok((neighbors::admit(&mut self.city, i), None)),
            "认了" => return,
            _ => Ok((neighbors::refuse(&mut self.city, i, false), None)),
        };
        match result {
            Ok((m, lane)) => {
                let mut changes = before.changes(&self.city);
                let difference = (self.city.neighbors.list[i].relation - relation).round();
                if difference != 0.0 { changes.push(("邻县关系", format!("{difference:+.0} 点"))); }
                let historical = self.city.neighbors.historical;
                let plate = if historical { folio::river_neighbor(ask.kind) } else { folio::neighbor(ask.kind) };
                let choice = if historical {
                    match decision {
                        "全应" | "半应" => neighbor_cases::choice(ask.kind, decision == "半应").map_or(decision, |option| option.label),
                        _ => "说明难以抽调",
                    }
                } else { decision };
                let mut receipt = folio::neighbor_receipt(i, plate, self.watch.time, choice, &m, changes);
                if historical { receipt.title = plate.1; }
                if lane.is_some() { receipt.status = "在途"; }
                let index = self.file(receipt);
                if let Some(lane) = lane { self.watch.link_receipt(lane, index); }
                self.say(m);
            }
            Err(r) => self.say(Msg::new(Kind::Warn, r)),
        }
    }

    /// 换景：从此刻正在显示的画面淡入新景。
    fn enter_scene(&mut self, id: u8) {
        let idf = id as f32;
        if (self.scene_to - idf).abs() < 0.01 {
            return;
        }
        let cur = self.scene_from + (self.scene_to - self.scene_from) * self.scene_t;
        self.scene_from = cur;
        self.scene_to = idf;
        self.scene_t = 0.0;
        ui::set_place(id);
    }


    fn reset_run(&mut self, seed: Option<u32>) {
        self.seed = seed.unwrap_or_else(|| self.seed.wrapping_mul(1664525).wrapping_add(1013904223));
        self.city = City::new(self.seed);
        self.watch = Watch::new();
        self.desk = Desk::default();
        self.desk_intro = DeskIntro::Legacy;
        self.field_first = false;
        self.lead = Lead::default();
        self.running = false;
        self.pace = 0.0;
        self.vis_light = 0.25;
        self.vis_boat = 0.0;
        self.vis_oar = 0.0;
        self.log.clear();
        self.receipts.clear();
        self.detail_receipts.clear();
        self.accounts = Accounts::default();
        ui::close_accounts();
        self.latest_receipt = None;
        self.journal = None;
        self.written_entries = None;
        ui::show("save-error", false);
        ui::show("folio-latest", false);
        self.fired.clear();
        self.pending = None;
        self.gate = None;
        self.gate_ready = false;
        self.ev_step = 0;
        self.ev_known.clear();
        self.cast_seen.clear();
        self.tips.clear();
        self.draft = None;
        self.verification_draft = None;
        self.proof_trial = None;
        ui::show("verification-trial", false);
        if let Some(main) = ui::el("ui") { let _ = main.remove_attribute("data-verification"); }
        self.council = None;
        self.neighbors_open = false;
        self.accords = Accords::default();
        self.story = Story::default();
        self.phase = Phase::Plan;
        self.vis_rain = 0.5;
        self.vis_water = 0.64;
        self.flash = 0.0;
        self.breach_fx = 0.0;
        self.shake = 0.0;
        self.scene_from = 0.0;
        self.scene_to = 0.0;
        self.scene_t = 1.0;
        self.manual_scene = None;
        self.tut = None;
        self.dirty = true;
        ui::hide_veil();
        ui::hide_event();
        county_ui::close();
        ui::show_gate(false);
        ui::set_place(0);
    }

    fn start_run(&mut self, seed: Option<u32>, historical_neighbors: bool, progressive_desk: bool, field_first: bool, revised_balance: bool) {
        self.reset_run(seed);
        if !revised_balance { self.city = City::with_balance(self.seed, false); }
        self.field_first = field_first;
        if progressive_desk { self.desk_intro = DeskIntro::Handoff; }
        if historical_neighbors { self.city.neighbors.enable_historical(); }
        self.county_reports();
        if field_first {
            // 新局直接在县署接报。旧开场留给按原指令复演的存档。
            self.fired.push("opening");
            self.enter_scene(1);
            self.scene_from = self.scene_to;
            self.scene_t = 1.0;
        } else if let Some(ev) = events::scripted(1) { self.present(ev); }
    }

    fn begin_campaign(&mut self) {
        self.saved_raw = saved_campaign();
        self.start_run(None, true, true, true, true);
        self.journal = Some(progress::Journal::new(self.seed));
        self.save_campaign();
    }

    fn campaign_signature(&self) -> u64 {
        let city = &self.city;
        let jobs: Vec<_> = self.watch.jobs.iter()
            .map(|job| (job.name(), job.due, job.receipt.and_then(|index| self.journal_receipt(index)))).collect();
        let pending = self.pending.map(|event| event.id);
        progress::signature(&format!(
            "{:?}|{pending:?}|{}|{}|{:?}|{:?}|{jobs:?}|{}|{}|{}",
            self.phase, self.watch.time, city.rng.state(),
            [city.silver, city.grain, city.labor, city.pop, city.dead, city.morale, city.court, city.water],
            city.sections.map(|bank| [bank.dike, bank.wet, bank.hazard]),
            self.receipts.len() - self.detail_receipts.len(), self.ev_step, self.fired.len(),
        ))
    }

    fn save_campaign(&mut self) {
        let Some(journal) = self.journal.as_ref() else { return; };
        let count = journal.entries.len();
        if self.replaying || self.written_entries == Some(count) { return; }
        let signature = self.campaign_signature();
        let Some(journal) = self.journal.as_mut() else { return; };
        journal.day = self.city.day;
        journal.time = self.watch.time;
        journal.signature = signature;
        let raw = journal.encode();
        let result = game_storage().and_then(|storage| {
            let disk = storage.get_item(progress::KEY).ok()?;
            if disk != self.saved_raw { return Some(false); }
            storage.set_item(progress::KEY, &raw).ok()?;
            Some(true)
        });
        let note = match result {
            Some(true) => {
                self.saved_raw = Some(raw);
                self.written_entries = Some(count);
                ""
            }
            Some(false) => "另一窗口已更新存档，本窗口的进度暂未写入。",
            None => "本浏览器暂时无法写入存档，当前进度尚未保存。",
        };
        ui::set_text("save-error", note);
        ui::show("save-error", !note.is_empty());
    }

    fn start_demo(&mut self, try_river_choice: bool) {
        self.reset_run(None);
        self.city.day=26;
        self.city.begin_day();
        self.city.river_decided = !try_river_choice;
        self.city.breach=1;
        self.city.breach_sec=3;
        self.city.water=3.53;
        self.city.flood=4.0;
        self.city.bundles=1;
        self.city.grain=4800.0;
        self.city.silver=1800.0;
        self.watch.time=25*24+7;
        self.fired.clear();
        self.pending=None;
        self.phase=Phase::Plan;
        ui::hide_event();
        if try_river_choice {
            self.present(events::get("river"));
            return;
        }
        self.say(Msg::new(Kind::Info,"试局 · 南堤有口，库里只剩一垛秸料。朱仙镇今早有人来谈船脚。"));
        self.county_reports();
        self.dirty=true;
    }

    fn start_verification(&mut self, scenario: verification::Scenario) {
        self.reset_run(Some(1841));
        self.city.day = scenario.day();
        self.city.begin_day();
        scenario.prepare(&mut self.city);
        self.watch.time = (self.city.day - 1) * 24 + 23;
        self.manual_scene = Some(2);
        self.enter_scene(2);
        self.proof_trial = Some(verification::Trial::new(scenario, &self.city));
        if let Some(main) = ui::el("ui") { let _ = main.set_attribute("data-verification", ""); }
        ui::show("verification-trial", true);
    }

    fn start_gate_demo(&mut self) {
        self.reset_run(None);
        self.city = City::new(1841);
        self.city.day = 12;
        self.city.begin_day();
        self.watch.time = 11 * 24 + gate::OPEN;
        self.open_gate(true);
    }

    fn start_neighbor_demo(&mut self) {
        const DAY: u32 = 6;
        self.reset_run(Some(1841));
        self.city.neighbors.enable_historical();
        self.city.day = DAY;
        self.city.begin_day();
        self.city.flood = 1.6;
        self.city.fresh_report();
        self.watch.time = (DAY - 1) * 24 + watch::START_HOUR;
        self.phase = Phase::Plan;
        self.neighbors_open = true;
        for note in neighbors::tick_at(&mut self.city, DAY, true) { self.say(note); }
        self.dirty = true;
    }

    fn open_gate(&mut self, trial: bool) {
        self.gate = Some(gate::Operation::new(trial, self.gate_ready));
        self.phase = Phase::Gate;
        self.running = false;
        self.manual_scene = None;
        self.caption_until = 0.0;
        ui::clear_caption();
        self.enter_scene(2);
        ui::show_gate(true);
        self.dirty = true;
    }

    fn present(&mut self, ev: &'static EventDef) {
        if ev.id != "opening" && self.desk_intro.next().is_some() { self.desk_intro = DeskIntro::Full; }
        self.council = None;
        self.neighbors_open = false;
        self.fired.push(ev.id);
        if let Some(report) = events::arrive(&mut self.city, ev) { self.say(report); }
        if ev.id == "xiangfu_gate" {
            self.open_gate(false);
            return;
        }
        self.running = false;
        self.manual_scene = None;
        if ev.id == "court_session" {
            self.city.court_last = self.city.day;
        }
        self.enter_scene(events::place(ev.id));
        self.pending = Some(ev);
        self.phase = Phase::Event;
        // 上一场的字幕不带进这一场；刚弹出的一瞬也不收点击，免得上一下的点击落进选项。
        self.caption_until = 0.0;
        ui::clear_caption();
        self.ev_at = web_sys::window()
            .and_then(|w| w.performance())
            .map(|p| p.now())
            .unwrap_or(0.0);
        // 这一场开演时谁已经见过面；生面孔会先亮一张身份卡。
        self.ev_step = 0;
        self.ev_known = self.cast_seen.clone();
        for who in events::speakers(ev.id) {
            if !self.cast_seen.contains(&who) {
                self.cast_seen.push(who);
            }
        }
        ui::show_event(ev, &self.city, &self.watch, &self.story, 0, &self.ev_known);
    }

    fn dispatch(&mut self, id: &str, target: Option<usize>) {
        let spec = watch::spec(id);
        if self.watch.busy(spec.lane) {
            self.say(Msg::new(Kind::Warn, format!("{}还没回来，且等一等。", spec.lane.word())));
            self.dirty = true;
            return;
        }
        let before = folio::Snapshot::take(&self.city);
        match self.city.issue_order(id, target) {
            Ok(ticket) => {
                self.watch.issue(spec.lane, spec.hours, Work::Order(ticket));
                if let Some(proof) = self.proof_trial.as_mut().filter(|proof| proof.scenario.order() == id) {
                    proof.issue(&self.city, self.watch.time);
                }
                let destination = ticket.target.map_or("", |bank| game::SEC_NAMES[bank]);
                let note = format!("{}领差。去{destination}办「{}」，约 {} 小时回报。", spec.lane.word(), ticket.def.name, spec.hours);
                let note = if destination.is_empty() {
                    format!("{}领差，约 {} 小时回报。", spec.lane.word(), spec.hours)
                } else { note };
                let index = self.file_detail(folio::Receipt::order(ticket.def, self.watch.time, "在办", &note, before.changes(&self.city)));
                self.watch.link_receipt(spec.lane, index);
                self.say(Msg::new(Kind::Info, note));
            }
            Err(r) => self.say(Msg::new(Kind::Warn, r)),
        }
        self.dirty = true;
    }

    fn dispatch_field(&mut self, task: Task) {
        let Some(lane) = watch::field_lane(task) else { return; };
        if let Some(reason) = self.watch.field_lack(task, &self.city, &self.desk) {
            self.say(Msg::new(Kind::Warn, reason));
            self.dirty = true;
            return;
        }
        let before = folio::Snapshot::take(&self.city);
        if let Err(reason) = self.desk.begin(task, &mut self.city) {
            self.say(Msg::new(Kind::Warn, reason));
            self.dirty = true;
            return;
        }
        self.city.ap -= 1;
        self.watch.issue(lane, task.hours(), Work::FieldOrder(task));
        let note = format!("{}领差：{}。约{}小时回报。", lane.word(), task.field_subject(), task.hours());
        let index = self.file(field_receipt(task, self.watch.time, "已交办", &note, before.changes(&self.city)));
        self.watch.link_receipt(lane, index);
        self.say(Msg::new(Kind::Info, note));
        self.dirty = true;
    }

    fn attend(&mut self, task: Task, now: f64) {
        if self.phase != Phase::Plan || self.draft.is_some() || self.council.is_some() || self.neighbors_open
            || task.place() != self.scene_to as u8 || self.watch.busy(Lane::Magistrate) {
            return;
        }
        let before = folio::Snapshot::take(&self.city);
        if let Err(reason) = self.desk.begin(task, &mut self.city) {
            self.say(Msg::new(Kind::Warn, reason));
            self.dirty = true;
            return;
        }
        self.watch.issue(Lane::Magistrate, task.hours(), Work::Personal(task));
        let note = format!("你去办「{}」，约 {} 小时办完。", task.field_subject(), task.hours());
        let index = self.file_detail(field_receipt(task, self.watch.time, "在办", &note, before.changes(&self.city)));
        self.watch.link_receipt(Lane::Magistrate, index);
        self.say(Msg::new(Kind::Info, note));
        self.manual_scene = Some(task.place());
        self.running = true;
        self.pace = now + 850.0;
        self.dirty = true;
    }

    fn sweep(&mut self, now: f64) {
        if self.phase != Phase::Plan || self.draft.is_some() || self.council.is_some() || self.neighbors_open { return; }
        self.running = false;
        let stop_for_risks = ui::forecasts_stop_waiting() && !self.guides_first_case();
        let urgent = |app: &Self| crate::risk::collect(&app.city, &app.watch, &app.desk, &app.accords, &app.story, app.gate_ready)
            .into_iter().filter(|alert| alert.urgent).map(|alert| alert.key).collect::<Vec<_>>();
        let mut known = if stop_for_risks { urgent(self) } else { Vec::new() };
        // 长候最多推到子正，回报、洪峰与进场对白均会截停。
        for _ in 0..24 {
            if self.step_hour(now) || self.phase != Phase::Plan { break; }
            if stop_for_risks {
                let active = urgent(self);
                if active.iter().any(|key| !known.contains(key)) { break; }
                known = active;
            }
        }
    }

    fn county_reports(&mut self) -> bool {
        let before = folio::Snapshot::take(&self.city);
        let notes = self.story.tick(&mut self.city, self.watch.time);
        let expired: Vec<_> = notes.iter().filter(|note| note.kind == Kind::Warn).map(|note| note.text.as_str()).collect();
        if !expired.is_empty() {
            self.file_detail(folio::Receipt::dispatch("县务逾期", folio::Subject::Papers,
                self.watch.time, "已逾期", &expired.join(" "), before.changes(&self.city)));
        }
        let arrived = !notes.is_empty();
        for note in notes { self.say(note); }
        arrived
    }

    /// 走一格；碰到需要停下来看的事就返回 true。
    fn step_hour(&mut self, now: f64) -> bool {
        let gate_active = self.phase == Phase::Gate && self.gate.as_ref().is_some_and(|op| !op.finished);
        if !(self.phase == Phase::Plan || gate_active) || self.draft.is_some() || self.council.is_some() || self.neighbors_open || county_ui::is_open() { return true; }
        if let Some(journal) = &mut self.journal { journal.entries.push(progress::Entry::Hour); }
        let ready = self.watch.tick();
        let hour = self.watch.hour();
        let mut return_to_draft = None;
        if !gate_active && self.manual_scene.is_none() {
            // 城主的这一天：夜坐衙、晨巡堤、午升堂、暮入市、夜守堤。
            let want = match hour {
                0..=5 => 1,
                6..=9 => 0,
                10..=14 => 1,
                15..=18 => 2,
                _ => 0,
            };
            self.enter_scene(want);
        }
        let mut news = !ready.is_empty() || hour == 0;
        if self.city.day == 12 && hour == 8 {
            let note = Msg::new(Kind::Warn, "南门来报：17时要用船。堤上可以先把砖移到近埠，赶在天黑前省一趟水路。");
            self.file(folio::Receipt {
                title: "南门备船", plate: folio::event("xiangfu_gate"), time: self.watch.time,
                decision: None, status: "来报", note: note.text.clone(), changes: Vec::new(), dispatched: None, source: "", case_id: None,
            });
            self.say(note);
            self.running = false;
            news = true;
        }
        let before_water = folio::Snapshot::take(&self.city);
        if let Some((m, crest)) = self.city.water_hour(hour) {
            let title = if m.kind == Kind::Bad { "水逼堤顶" } else if crest { "洪峰抵城" } else { "塘报递到" };
            self.file(folio::Receipt {
                title, plate: folio::Plate(folio::Subject::River, "上游洪峰与沿城堤防"), time: self.watch.time,
                decision: None, status: "水报", note: m.text.clone(), changes: before_water.changes(&self.city), dispatched: None, source: "", case_id: None,
            });
            self.say(m);
            ui::caption(
                if crest { "志桩陡涨" } else { "塘报递到" },
                &format!("{:02}:00 · 上游水势", hour),
            );
            self.caption_until = now + 2200.0;
            news = true;
            self.running = false;
        }
        for job in ready {
            if job.lane == Lane::Boat { self.vis_boat = 1.0; }
            let before = folio::Snapshot::take(&self.city);
            let before_funds = self.funds();
            let proof = matches!(job.work, Work::Order(ticket)
                if self.proof_trial.as_ref().is_some_and(|trial| trial.awaiting(ticket.def.id)));
            let same_day = job.start / 24 == self.watch.time / 24;
            let old_relation = if let Work::NeighborAid(aid) = job.work {
                self.city.neighbors.list[aid.county].relation
            } else { 0.0 };
            let old_north = self.city.sections[1];
            let msg = match job.work {
                Work::Order(ticket) => {
                    let raised_bank = ticket.target.filter(|_| ticket.def.id == "dike");
                    let old_height = raised_bank.map(|bank| self.city.sections[bank].dike);
                    let msg = self.city.finish_order(ticket);
                    if let Some((bank, height)) = raised_bank.zip(old_height) {
                        self.lead.dike |= self.city.sections[bank].dike > height;
                    }
                    msg
                }
                Work::Gate(trip) => self.gate.as_mut().expect("船班属于南门抢险").land(trip, &mut self.city),
                Work::GatePrep => {
                    self.gate_ready = true;
                    Msg::new(Kind::Good, "搬砖的回来了。砖已放在近埠，晚间运到门洞只需一个小时。")
                }
                Work::StoryOrder(id, _, i) => events::complete_reserved(&mut self.city, events::get(id), i),
                Work::NeighborAid(aid) => neighbors::finish(&mut self.city, aid),
                Work::Mouth(stage,count,_) => self.city.finish_mouth(stage,count),
                Work::Personal(task) | Work::FieldOrder(task) => self.desk.finish(task, &mut self.city, self.watch.time),
                Work::CountyCase(id, index) => self.story.finish(id, index, &mut self.city, same_day),
            };
            if job.returns_crew_at(self.watch.time) {
                self.city.labor += job.work.crew();
            }
            let outcome = msg.kind;
            match job.work {
                Work::Order(ticket) if ticket.def.id == "report" => self.lead.report = true,
                Work::Order(ticket) if ticket.def.id == "inspect" && outcome == Kind::Good => {
                    self.desk.last_patrol = Some(self.watch.time);
                }
                Work::Personal(Task::StoreGrain) | Work::FieldOrder(Task::StoreGrain)
                    if matches!(outcome, Kind::Good) => self.lead.store = true,
                _ => {}
            }
            if let Work::Personal(task) = job.work {
                self.story.note_personal(task, outcome);
                if task.is_observation() {
                    return_to_draft = self.verification_draft.take().filter(|_| task.place() == self.scene_to as u8);
                }
            }
            match job.work {
                Work::Order(ticket) => {
                    let receipt = folio::Receipt::order(ticket.def, self.watch.time, "已回报", &msg.text, before.changes(&self.city));
                    self.conclude_receipt(receipt, job.receipt);
                    if proof {
                        if let (Some(trial), Some(index)) = (self.proof_trial.as_mut(), self.latest_receipt) {
                            trial.finish(&self.city, self.watch.time, index);
                        }
                    }
                }
                Work::FieldOrder(task) | Work::Personal(task) => {
                    let status = if matches!(outcome, Kind::Warn | Kind::Bad) { "已回报" } else { "已办结" };
                    let mut changes = before.changes(&self.city);
                    let reserve = self.desk.reserve - before_funds.reserve;
                    if reserve != 0.0 { changes.push(("高仓粮", format!("{reserve:+.0} 石"))); }
                    let receipt = field_receipt(task, self.watch.time, status, &msg.text, changes);
                    self.conclude_receipt(receipt, job.receipt);
                }
                Work::GatePrep => self.conclude_receipt(folio::Receipt::dispatch(
                    "转砖近埠", folio::Subject::Gate, self.watch.time, "已办结", &msg.text,
                    vec![("运砖船程", "2 小时 → 1 小时".into())]
                ), job.receipt),
                Work::StoryOrder(id, _, index) => {
                    let status = if matches!(outcome, Kind::Warn | Kind::Bad) { "未成" } else { "已办结" };
                    self.conclude_receipt(folio::Receipt::event(events::get(id), self.watch.time, index,
                        status, &msg, before.changes(&self.city)), job.receipt);
                }
                Work::NeighborAid(aid) => {
                    let mut changes = before.changes(&self.city);
                    let relation = (self.city.neighbors.list[aid.county].relation - old_relation).round();
                    if relation != 0.0 { changes.push(("邻县关系", format!("{relation:+.0} 点"))); }
                    if aid.historical {
                        for (label, delta) in [
                            ("北堤隐患", (self.city.sections[1].hazard - old_north.hazard) * 100.0),
                        ] {
                            if delta.abs() >= 0.01 { changes.push((label, format!("{delta:+.2}"))); }
                        }
                    }
                    let fallback = if aid.half { "半应" } else { "全应" };
                    let (plate, decision) = if aid.historical {
                        (folio::river_neighbor(aid.kind), neighbor_cases::choice(aid.kind, aid.half).map_or(fallback, |option| option.label))
                    } else { (folio::neighbor(aid.kind), fallback) };
                    let mut receipt = folio::neighbor_receipt(aid.county, plate, self.watch.time, decision, &msg, changes);
                    if aid.historical { receipt.title = plate.1; }
                    self.conclude_receipt(receipt, job.receipt);
                }
                Work::CountyCase(id, index) => {
                    if let Some(case) = story::find(id) {
                        let status = if matches!(self.story.state(case), Status::Done(_)) { "已验" } else { "回报" };
                        self.conclude_receipt(folio::Receipt {
                            title: case.title, plate: folio::case(id, case.exhibit), time: self.watch.time,
                            decision: Some(case.options[index].label), status, note: msg.text.clone(),
                            changes: before.changes(&self.city), dispatched: None, source: "", case_id: Some(id),
                        }, job.receipt);
                    }
                }
                Work::Mouth(_, _, _) => {
                    self.file(folio::Receipt {
                        title: "合龙回报", plate: folio::Plate(folio::Subject::River, "口门上的缆索、埽料与木签"),
                        time: self.watch.time, decision: Some(job.name()), status: "回报",
                        note: msg.text.clone(), changes: before.changes(&self.city), dispatched: None, source: "", case_id: None,
                    });
                }
                _ => {}
            }
            self.account_change(job.name(), before_funds, &msg.text, job.receipt);
            self.say(msg);
            let before_accord = folio::Snapshot::take(&self.city);
            if let Some(note) = self.accords.completed(&mut self.city, job.work, outcome) {
                let changes = before_accord.changes(&self.city);
                if note.bulletin.is_some() {
                    self.say_with_changes(note, changes);
                } else {
                    self.file_detail(folio::Receipt::dispatch("约定兑现", folio::Subject::Papers,
                        self.watch.time, "已销约", &note.text, changes));
                    self.say(note);
                }
            }
            ui::caption(job.name(), &format!("{:02}:00 · 回报", hour));
            self.caption_until = now + 2000.0;
            self.running = false;
        }
        if gate_active {
            if let Some(op) = self.gate.as_mut() {
                let updates = op.tick(&mut self.city, &mut self.watch);
                let gate_receipt = op.finished.then(|| folio::gate_receipt(op, self.watch.time));
                if op.finished && !op.trial {
                    self.story.record_gate(op.saved, op.bricks, op.door_flooded);
                }
                if !updates.is_empty() {
                    self.running = false;
                    news = true;
                }
                for m in updates { self.say(m); }
                if let Some(receipt) = gate_receipt { self.file(receipt); }
            }
        }
        let before_breach = folio::Snapshot::take(&self.city);
        for m in self.city.river_risk() {
            if m.kind == Kind::Big {
                self.file(folio::Receipt {
                    title: "河堤决口", plate: folio::Plate(folio::Subject::River, game::SEC_NAMES[self.city.breach_sec]),
                    time: self.watch.time, decision: None, status: "急报", note: m.text.clone(),
                    changes: before_breach.changes(&self.city), dispatched: None, source: "", case_id: None,
                });
                self.breach_fx = 1.0;
                self.shake = 1.0;
                self.flash = 0.9;
                ui::caption("堤 决", &format!("{:02}:00", hour));
                self.caption_until = now + 2600.0;
                news = true;
                self.running = false;
            }
            self.say(m);
        }
        if hour == 0 && self.city.ending.is_none() {
            let before_promises = folio::Snapshot::take(&self.city);
            let overdue = self.accords.close_due(&mut self.city);
            if !overdue.is_empty() {
                let note = overdue.iter().map(|note| note.text.as_str()).collect::<Vec<_>>().join(" ");
                self.file_detail(folio::Receipt::dispatch("约定失期", folio::Subject::Papers,
                    self.watch.time, "已失约", &note, before_promises.changes(&self.city)));
            }
            for note in overdue { self.say(note); }
            let before_night = folio::Snapshot::take(&self.city);
            let (settlement, withheld) = self.city.settle_day();
            let mut night_effects = before_night.night_changes(&self.city);
            night_effects.push(("疫势变化缘由", self.city.plague_last.clone()));
            for note in settlement { self.say(note); }
            let last_night = self.city.day >= game::DAYS;
            let next_day = self.city.day + 1;
            let old_crew = self.city.labor;
            let before_letters = folio::Snapshot::take(&self.city);
            let before_funds = self.funds();
            let letters = neighbors::tick_at(&mut self.city, next_day, !last_night);
            let incoming_crew = self.city.labor - old_crew;
            if !letters.is_empty() {
                let changes = before_letters.changes(&self.city);
                if !changes.is_empty() {
                    let index = self.file_detail(folio::Receipt::dispatch("邻县夜间往来", folio::Subject::Papers,
                        self.watch.time, "已结", "这些变动已在夜里入账。缘由见当夜各封回文。", changes));
                    self.account_change("邻县夜间往来", before_funds, "见当夜回文。", Some(index));
                }
                for m in letters { self.say(m); }
                self.running = false;
                news = true;
            }
            self.county_reports();
            self.city.check_outcome(last_night);
            if self.city.ending.is_none() {
                let occupied = self.watch.occupied_crew();
                self.city.advance_day(withheld, occupied, incoming_crew);
                let roster = self.city.labor;
                self.story.morning_roll(&mut self.city);
                let withheld_pay = roster - self.city.labor;
                night_effects.push(("新一日可调夫役", format!("{:.0} 人", self.city.labor)));
                for (name, people) in [
                    ("病家与村里留人少到", withheld), ("跨夜仍在当差", occupied), ("欠工钱扣班", withheld_pay),
                    ("联呈放人回田", self.city.field_leave_on(self.city.day)),
                ] {
                    if people >= 0.5 { night_effects.push((name, format!("{people:.0} 人"))); }
                }
            }
            self.accounts.note_night_effects(self.watch.time, night_effects);
        }
        self.city.check_outcome(false);
        if !self.finish_if_ended() && !gate_active {
            if self.county_reports() {
                self.running = false;
                news = true;
            }
            self.city.check_outcome(false);
            if !self.finish_if_ended() {
                if let Some(ev) = self.next_event(hour) {
                    self.present(ev);
                    news = true;
                }
            }
        }
        // 真有急件时，保留所有相关入口，即使交接还没讲完。
        if self.desk_intro.next().is_some() && (self.city.day >= 3 || self.city.breach > 0
            || self.city.bank_clearance(self.city.critical_bank()) < 0.4 || self.city.neighbors.pending() > 0) {
            self.desk_intro = DeskIntro::Full;
        }
        if self.coach() { news = true; }
        if self.phase == Phase::Plan && return_to_draft.is_some() {
            self.draft = return_to_draft;
        }
        self.dirty = true;
        news
    }

    fn finish_if_ended(&mut self) -> bool {
        let Some(ending) = self.city.ending.as_ref() else { return false; };
        if self.phase != Phase::Over {
            self.phase = Phase::Over;
            self.running = false;
            self.pending = None;
            self.gate = None;
            ui::show_gate(false);
            ui::ending(&self.city, ending, &self.accords, &self.story);
            self.dirty = true;
        }
        true
    }

    /// 头七日任务条：每件只判一次，全部从已有的差务状态里读。
    fn lead_done(&self, i: usize) -> bool {
        match i {
            0 => self.lead.dike,
            1 => self.desk.counted > 0,
            2 => self.desk.visited > 0,
            3 => self.lead.council,
            4 => self.lead.report,
            5 => self.lead.store || self.desk.reserve > 0.0,
            6 => self.accords.active.iter().any(|p| p.is_some())
                || self.accords.kept + self.accords.broken > 0,
            _ => false,
        }
    }

    fn guides_first_case(&self) -> bool {
        matches!(self.desk_intro, DeskIntro::Legacy | DeskIntro::Handoff)
            && self.city.day <= 3 && self.city.breach == 0
            && !self.tips.contains(&"first-case-receipt")
            && !self.tips.contains(&"arrival-skipped")
            && story::find(1).is_some_and(|case| matches!(self.story.state(case),
                Status::Open { .. } | Status::Working(_) | Status::Done(_)))
    }

    fn strategy_ready(&self) -> bool {
        self.field_first && self.city.strategy == 0 && matches!(self.desk_intro, DeskIntro::Market | DeskIntro::Full)
    }


    /// 只在第一次撞见时提一句，把孤立的数值说成可办的事。
    fn coach(&mut self) -> bool {
        if self.phase != Phase::Plan || self.tut.is_some() || self.pending.is_some() || self.guides_first_case() {
            return false;
        }
        let hint_level = web_sys::window().and_then(|window| window.document())
            .and_then(|doc| doc.document_element())
            .and_then(|root| root.get_attribute("data-campaign-hints"));
        if hint_level.as_deref() != Some("frequent") { return false; }
        let day = self.city.day;
        let price = self.city.price;
        let plague = self.city.plague;
        let grain = self.city.grain;
        let need = self.city.daily_grain_need();
        let court = self.city.court;
        let mut top = 0;
        let mut low = 0;
        for i in 1..self.city.factions.len() {
            if self.city.factions[i].value > self.city.factions[top].value { top = i; }
            if self.city.factions[i].value < self.city.factions[low].value { low = i; }
        }
        let spread = self.city.factions[top].value - self.city.factions[low].value;
        let margin = self.city.bank_clearance(self.city.critical_bank());
        let breach = self.city.breach;
        let broken = self.accords.broken;
        let seen = |tips: &[&'static str], id: &str| tips.iter().any(|t| *t == id);
        let pick: Option<(&'static str, &'static str)> = if breach > 0 && !seen(&self.tips, "breach") {
            Some(("breach", "师爷：口门既开，先定河势。定了河势才谈堵口：挂缆、巡堤验漏、填漏压实，一步不能省。秸料按垛算，料价随米价走。"))
        } else if margin < 0.7 && !seen(&self.tips, "water") {
            Some(("water", if margin < 0.55 {
                "师爷：水上得比预想快。汛情栏右首写着距堤顶还剩几尺——那几尺没了，就是漫顶。"
            } else {
                "师爷：水离堤顶不到七尺了。别只看今天，按这个雨势，再过几日就要贴顶。"
            }))
        } else if price >= 0.72 && !seen(&self.tips, "price") {
            Some(("price", "师爷：米价上了七钱，民心会一天天往下磨。开仓平粜能压价，也会得罪商贾；籴粮反倒把价再抬起来。"))
        } else if plague >= 30.0 && !seen(&self.tips, "plague") {
            Some(("plague", "师爷：疫气上了三十。洪水、饥荒、棚户拥挤都会添疫；施药、掩骼、分棚错队能压住。疫气重了，商税也收不上。"))
        } else if grain < need * 10.0 && !seen(&self.tips, "grain") {
            Some(("grain", "师爷：仓粮只够十日了。可在市井籴粮，或劝分富户；粮一尽，就要出饿殍。"))
        } else if court <= 42.0 && !seen(&self.tips, "court") {
            Some(("court", if self.city.river_relief_balance {
                "师爷：朝誉未到四十五，眼下递不了请赈奏疏。可先查邻县回文。输粟要交九百石，办成回六点声望；请赈拨下银粮后会扣九点，来回办一趟也补不齐。朝誉低于十五就会罢官。"
            } else {
                "师爷：朝誉未到四十五，眼下递不了请赈奏疏。可查邻县回文，或输粟九百石，办成加九点。请赈到账会扣九点。朝誉低于十五就会罢官。"
            }))
        } else if day >= 20 && self.city.court_last == 0 && !seen(&self.tips, "session") {
            Some(("session", "师爷：今日是五方堂议之期。府库只够顾一边，今日偏向谁，另一边都记着。"))
        } else if self.city.neighbors.pending() > 0 && !seen(&self.tips, "neighbor") {
            Some(("neighbor", if self.city.neighbors.historical {
                "师爷：邻县急函到了。先看河路和回覆限期，再比哪一班人腾得出。定下的差事，还要等回报。"
            } else {
                "师爷：邻县簿里有信等着覆。陈留要水报，封丘要夫料，中牟往这边送人。三日不回，就当辞了——辞了也记在邻封的公文里。"
            }))
        } else if day >= 12 && spread >= 20.0 && self.city.factions[top].value >= 62.0
            && self.city.factions[low].value <= 45.0 && !seen(&self.tips, "power") {
            Some(("power", "师爷：五方的秤已经歪了。势盛的一方会自己找上门来压另一方；要么扶一把弱的，要么早做打算。"))
        } else if broken > 0 && !seen(&self.tips, "broken") {
            Some(("broken", "师爷：上一约失期，对方记了怨。讨人情或赔礼都能缓，但人情只有几份，用一次少一次。"))
        } else if day >= 90 && !seen(&self.tips, "end") {
            Some(("end", "师爷：百日将满。决口两次、民变、城空、罢官，都会在期满前先收场；撑到最后，才论完城、守城。"))
        } else {
            None
        };
        let Some((id, text)) = pick else { return false; };
        self.tips.push(id);
        self.say(Msg::new(Kind::Info, text));
        self.running = false;
        true
    }

    fn next_event(&mut self, hour: u32) -> Option<&'static EventDef> {
        if self.city.breach > 0 && !self.city.river_decided {
            return Some(events::river_event());
        }
        if hour >= watch::schedule(self.city.day) {
            if let Some(ev) = events::scripted(self.city.day) {
                if !self.fired.contains(&ev.id) { return Some(ev); }
            }
        }
        if hour >= 3 {
            if let Some(ev) = events::followup(&mut self.city) { return Some(ev); }
        }
        if hour == 10 && self.city.day >= self.city.audit_day { return Some(events::censor_event()); }
        if hour == 11 {
            if let Some(ev) = events::court_call(&self.city, &self.fired) { return Some(ev); }
        }
        if hour >= 11 && self.city.day % 20 == 0 && self.city.day > self.city.court_last {
            return Some(events::court_session());
        }
        if hour == 13 {
            if let Some(ev) = events::faction_event(&self.city, &self.fired) { return Some(ev); }
        }
        if hour == 12 {
            if let Some(ev) = events::power_event(&self.city, &self.fired) {
                let slot = match ev.id {
                    "power_gentry_refugee" => Some(0),
                    "power_merchant_farmer" => Some(1),
                    "power_labor_gentry" => Some(2),
                    _ => None,
                };
                if let Some(i) = slot { self.city.power_done[i] = true; }
                self.city.polity.power_due = self.city.day + 12;
                return Some(ev);
            }
        }
        if hour == 15 && self.city.day < game::DAYS && self.city.rng.chance(0.42) {
            let cands = events::candidates(self.city.day, &self.fired);
            if !cands.is_empty() {
                let i = (self.city.rng.next_f() * cands.len() as f64) as usize;
                return Some(cands[i.min(cands.len() - 1)]);
            }
        }
        None
    }
}

fn game_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn saved_campaign() -> Option<String> {
    game_storage()?.get_item(progress::KEY).ok().flatten()
}

fn show_title(confirm_new: bool, message: &str) {
    let raw = saved_campaign();
    let resume = raw.as_deref().and_then(progress::Journal::decode).map(|entry| (entry.day, entry.time));
    let note = if !message.is_empty() { message }
        else if confirm_new { "另开一局会替换本浏览器里的正局存档。" }
        else if raw.is_some() && resume.is_none() { "现有存档无法读取。" }
        else { "" };
    ui::intro(resume, confirm_new, note);
}

fn resume_campaign(app: &Rc<RefCell<App>>) {
    let Some(raw) = saved_campaign() else { show_title(false, "本浏览器里暂无正局存档。"); return; };
    let Some(journal) = progress::Journal::decode(&raw) else { show_title(false, "现有存档无法读取。"); return; };
    {
        let mut app = app.borrow_mut();
        app.replaying = true;
        ui::suppress_replay_render(true);
        app.start_run(Some(journal.seed), journal.historical_neighbors, journal.progressive_desk, journal.field_first, journal.revised_balance);
        app.city.livelihood_watch = journal.livelihood_watch;
        app.city.midseason_relief = journal.midseason_relief;
        app.city.clinic_pressure_enabled = journal.clinic_pressure;
        app.city.civic_pressure = journal.civic_pressure;
        app.city.river_relief_balance = journal.river_relief_balance;
        app.city.livelihood_balance = journal.livelihood_balance;
        app.city.labor_petitions = journal.labor_petitions;
        app.city.scenario_porridge = journal.scenario_porridge;
        app.city.precise_story_records = journal.precise_story_records;
        app.story.separate_county_aid = journal.separate_county_aid;
    }
    for entry in &journal.entries {
        match entry {
            progress::Entry::Hour => { app.borrow_mut().step_hour(0.0); }
            progress::Entry::Action { name, id, index } => handle_action(app, name, id, *index, 0.0),
        }
    }
    let mut app = app.borrow_mut();
    app.replaying = false;
    ui::suppress_replay_render(false);
    if app.watch.time != journal.time || app.city.day != journal.day || app.campaign_signature() != journal.signature {
        app.reset_run(None);
        app.phase = Phase::Intro;
        show_title(false, "未能完整复原这一局，原存档仍保存在本浏览器。");
        return;
    }
    app.written_entries = Some(journal.entries.len());
    app.saved_raw = Some(raw);
    app.journal = Some(journal);
    app.running = false;
    app.dirty = true;
    app.scene_from = app.scene_to;
    app.scene_t = 1.0;
    app.caption_until = 0.0;
    app.ev_at = 0.0;
    ui::hide_veil();
    ui::clear_caption();
    ui::set_place(app.scene_to as u8);
    if let Some(index) = app.latest_receipt { app.mark_receipt(index); }
    match app.phase {
        Phase::Event => {
            if let Some(event) = app.pending {
                ui::show_event(event, &app.city, &app.watch, &app.story, 0, &app.ev_known);
                if app.ev_step > 0 { ui::show_event(event, &app.city, &app.watch, &app.story, app.ev_step, &app.ev_known); }
            }
        }
        Phase::Gate => ui::show_gate(true),
        Phase::Over => {
            if let Some(outcome) = app.city.ending.as_ref() {
                ui::ending(&app.city, outcome, &app.accords, &app.story);
            }
        }
        Phase::Plan => {
            if let Some(case) = app.story.selected.and_then(story::find) {
                county_ui::scene(&app.story, case, &app.city, &app.watch);
            }
        }
        Phase::Intro => show_title(false, ""),
    }
}

fn handle(app: &Rc<RefCell<App>>, act: &str, id: &str, i: usize, now: f64) {
    match act {
        "resume" => { resume_campaign(app); return; }
        "start" if saved_campaign().is_some() => { show_title(true, ""); return; }
        "start" | "new-run" | "restart" => { app.borrow_mut().begin_campaign(); return; }
        _ => {}
    }
    {
        let a = app.borrow();
        if matches!(act, "opt" | "dlgnext") && now - a.ev_at < 260.0 { return; }
    }
    handle_action(app, act, id, i, now);
    let mut a = app.borrow_mut();
    if progress::recordable(act) {
        if let Some(journal) = &mut a.journal {
            journal.entries.push(progress::Entry::Action { name: act.into(), id: id.into(), index: i });
        }
    }
    a.save_campaign();
}

fn field_receipt(task: Task, time: u32, status: &'static str, note: &str,
    changes: Vec<(&'static str, String)>) -> folio::Receipt {
    use folio::Subject;
    let subject = match task {
        Task::Brace(_) | Task::Survey(_) => Subject::River,
        Task::ServePorridge | Task::VisitShelter => Subject::Relief,
        Task::SplitQueue => Subject::Health,
        _ => Subject::Grain,
    };
    folio::Receipt {
        title: task.name(), plate: folio::Plate(subject, task.name()), time, decision: Some(task.name()),
        status, note: note.into(), changes, dispatched: None, source: "", case_id: None,
    }
}

fn handle_action(app: &Rc<RefCell<App>>, act: &str, id: &str, i: usize, now: f64) {
    let mut a = app.borrow_mut();
    let account_title = match act {
        "order-stamp" => a.draft.map(|draft| match draft {
            ui::Draft::Ordinary { order, .. } => order.name,
            ui::Draft::Field(task) => task.name(),
        }),
        "county-choose" => id.parse::<usize>().ok().and_then(story::find).map(|case| case.title),
        "opt" => a.pending.map(|ev| ev.title),
        "accord-sign" => Some("立约"),
        "favor" => Some("五方通融"),
        "nb-full" | "nb-half" | "nb-argue" | "nb-admit" | "nb-refuse" => Some("邻县往来"),
        "mouth-work" => Some("口门抢险"),
        "gate-place" => Some("南门船班"),
        "personal" => Task::from_action(id, i).map(Task::name),
        _ => None,
    };
    let before = account_title.map(|title| (title, a.funds(), a.receipts.len()));
    match act {
        "demo" => a.start_demo(false),
        "neighbor-demo" => a.start_neighbor_demo(),
        "gate-demo" => a.start_gate_demo(),
        "accounts-read" => {
            if id == "night" { a.accounts.focus_latest_night(); }
            else { a.accounts.mark_read(id == "alert"); }
            a.running = false;
            a.dirty = true;
        }
        "accounts-receipt" => {
            if i >= a.receipts.len() { return; }
            a.running = false;
            ui::close_accounts();
            county_ui::book(&a.story, &a.receipts, Some(i));
            a.dirty = true;
        }
        "personal" => {
            if let Some(task) = Task::from_action(id, i) {
                a.attend(task, now);
            }
        }
        "arrival-skip" => {
            if a.phase == Phase::Plan && a.guides_first_case() {
                a.tips.push("arrival-skipped");
                if a.desk_intro == DeskIntro::Handoff { a.desk_intro = DeskIntro::Full; }
                a.dirty = true;
            }
        }
        "desk-unfold" => {
            if a.phase != Phase::Plan || a.draft.is_some() || a.council.is_some() || a.neighbors_open { return; }
            let Some((expected, next)) = a.desk_intro.next() else { return; };
            if id == "full" {
                a.desk_intro = DeskIntro::Full;
            } else if id == expected && !a.guides_first_case() {
                a.desk_intro = next;
                let place = match next {
                    DeskIntro::River => 0,
                    DeskIntro::Supplies => 1,
                    DeskIntro::Market => 2,
                    _ => 1,
                };
                a.manual_scene = Some(place);
                a.enter_scene(place);
                if id == "neighbors" { a.neighbors_open = true; }
            } else { return; }
            a.running = false;
            a.dirty = true;
        }
        "field-check" => {
            let Some(task) = Task::from_action(id, i).filter(|task| task.is_observation()) else { return; };
            if a.phase != Phase::Plan || task.place() != a.scene_to as u8
                || a.council.is_some() || a.neighbors_open || a.watch.busy(Lane::Magistrate)
                || a.desk.unavailable(task, &a.city).is_some() { return; }
            a.verification_draft = a.draft.take();
            a.attend(task, now);
        }
        "field-plan" | "field-guide" => {
            let Some(task) = Task::from_action(id, i).filter(|task| watch::field_lane(*task).is_some())
            else { return; };
            if a.phase != Phase::Plan || a.council.is_some() || a.neighbors_open
                || (act == "field-plan" && task.place() != a.scene_to as u8) { return; }
            if act == "field-guide" {
                if id == "store" && a.guides_first_case() { a.tips.push("arrival-skipped"); }
                a.manual_scene = Some(task.place());
                a.enter_scene(task.place());
            }
            a.running = false;
            a.draft = Some(ui::Draft::Field(task));
            a.dirty = true;
        }
        "county-open" => {
            if a.phase != Phase::Plan { return; }
            let Some(case) = story::find(i) else { return; };
            if !matches!(a.story.state(case), Status::Open { .. }) { return; }
            a.running = false;
            a.draft = None;
            a.council = None;
            a.manual_scene = Some(case.place);
            a.enter_scene(case.place);
            a.story.selected = Some(i);
            a.dirty = true;
            county_ui::scene(&a.story, case, &a.city, &a.watch);
        }
        "county-inspect" => {
            if a.story.selected != Some(i) { return; }
            let Some(case) = story::find(i) else { return; };
            a.story.inspect(case);
            county_ui::scene(&a.story, case, &a.city, &a.watch);
        }
        "county-choose" => {
            if a.phase != Phase::Plan { return; }
            let Some(case) = id.parse::<usize>().ok().filter(|id| a.story.selected == Some(*id)).and_then(story::find) else { return; };
            let before = folio::Snapshot::take(&a.city);
            let App { story, city, watch, .. } = &mut *a;
            match story.start(case, i, city, watch) {
                Ok(note) => {
                    let receipt = folio::Receipt {
                        title: case.title, plate: folio::case(case.id, case.exhibit), time: a.watch.time,
                        decision: Some(case.options[i].label), status: "在办", note: note.text.clone(),
                        changes: before.changes(&a.city), dispatched: None, source: "", case_id: Some(case.id),
                    };
                    let index = a.file(receipt);
                    a.watch.link_receipt(case.options[i].lane, index);
                    county_ui::close();
                    a.say(note);
                    a.running = case.id != 1 || !a.guides_first_case();
                    a.pace = now + 850.0;
                }
                Err(_) => county_ui::scene(story, case, city, watch),
            }
            a.dirty = true;
        }
        "county-book" | "folio-latest" | "gate-folio" | "verification-receipt" => {
            let gate_done = act == "gate-folio" && a.phase == Phase::Gate
                && a.gate.as_ref().is_some_and(|op| op.finished);
            if !matches!(a.phase, Phase::Plan | Phase::Over) && !gate_done { return; }
            let focus = match act {
                "folio-latest" if a.guides_first_case() => a.receipts.iter().rposition(|receipt| receipt.case_id == Some(1)),
                "folio-latest" => a.latest_receipt,
                "verification-receipt" => a.proof_trial.as_ref().and_then(verification::Trial::receipt),
                "gate-folio" => a.receipts.iter().rposition(|r| r.title == "南门抢险" && r.status == "结报"),
                "county-book" if id == "first-case" =>
                    a.receipts.iter().rposition(|r| r.case_id == Some(1)),
                _ => None,
            };
            if focus.is_some_and(|index| a.receipts[index].case_id == Some(1))
                && story::find(1).is_some_and(|case| matches!(a.story.state(case), Status::Done(_)))
                && !a.tips.contains(&"first-case-receipt") {
                a.tips.push("first-case-receipt");
            }
            a.running = false;
            a.story.selected = None;
            county_ui::book(&a.story, &a.receipts, focus);
            a.dirty = true;
        }
        "county-archive" => {
            if a.phase != Phase::Plan { return; }
            a.running = false;
            a.story.selected = None;
            a.dirty = true;
        }
        "county-close" => {
            a.story.selected = None;
            county_ui::close();
        }
        "gate-prep" => {
            if a.phase != Phase::Plan || a.city.day != 12 || a.gate_ready || a.draft.is_some() { return; }
            if a.watch.hour() + gate::PREP_HOURS > gate::OPEN || a.watch.busy(Lane::Dike)
                || a.city.ap == 0 || gate::shortfall(&a.city, gate::PREP_COST).is_some() { return; }
            a.running = false;
            let before = folio::Snapshot::take(&a.city);
            let funds = a.funds();
            a.city.ap -= 1;
            a.city.apply(&gate::PREP_COST);
            a.watch.issue(Lane::Dike, gate::PREP_HOURS, Work::GatePrep);
            let note = "老杜领人先搬砖，三个小时后回报。";
            let receipt = folio::Receipt::dispatch("转砖近埠", folio::Subject::Gate,
                a.watch.time, "在办", note, before.changes(&a.city));
            let index = a.file_detail(receipt);
            a.watch.link_receipt(Lane::Dike, index);
            a.account_change("转砖近埠", funds, note, Some(index));
            a.say(Msg::new(Kind::Info, note));
            a.dirty = true;
        }
        "gate-place" => {
            let App { city, watch, gate, .. } = &mut *a;
            if let Some(m) = gate.as_mut().and_then(|op| op.dispatch(i, city, watch)) {
                a.running = false;
                a.say(m);
                a.dirty = true;
            }
        }
        "gate-hour" => {
            if a.phase != Phase::Gate { return; }
            a.running = false;
            a.step_hour(now);
        }
        "gate-flow" => {
            if !a.gate.as_ref().is_some_and(|op| !op.finished) { return; }
            a.running = !a.running;
            a.pace = now + 1050.0;
            a.dirty = true;
        }
        "gate-end" => {
            if !a.gate.as_ref().is_some_and(|op| op.finished) { return; }
            let trial = a.gate.take().is_some_and(|op| op.trial);
            ui::show_gate(false);
            if trial {
                a.phase = Phase::Intro;
                show_title(false, "");
            } else {
                a.phase = Phase::Plan;
                a.dirty = true;
            }
        }
        "mouth-work" => {
            if a.phase != Phase::Plan || a.draft.is_some() || a.watch.busy(Lane::Dike) { return; }
            a.running=false;
            if a.city.mouth==1 { a.dispatch("inspect",None); }
            else {
                let bank=a.city.breach_sec;
                match a.city.start_mouth() {
                    Ok((stage,count,h)) => {
                        a.watch.issue(Lane::Dike,h,Work::Mouth(stage,count,bank));
                        a.say(Msg::new(Kind::Info, if stage==0 {"河工把秸料抬下堤，先找下缆的地方。"} else {"沿木签一处处往下填料。老杜叫人且不要撤船。"}));
                    }
                    Err(r)=>a.say(Msg::new(Kind::Warn,r)),
                }
            }
            a.dirty=true;
        }
        "end" => { a.sweep(now); }
        "hour" => {
            a.running = false;
            a.step_hour(now);
        }
        "scene" | "guide-personal" => {
            a.draft = None;
            a.council = None;
            a.neighbors_open = false;
            a.manual_scene = Some(i as u8);
            a.enter_scene(i as u8);
            if act == "guide-personal" {
                a.running = false;
                ui::open_personal(id);
            }
            a.dirty = true;
        }
        "autoplay" => {
            if a.phase == Phase::Plan && a.draft.is_none() && a.council.is_none() && !a.neighbors_open {
                a.running = !a.running;
                a.pace = now + 850.0;
                a.dirty = true;
            }
        }
        "order-draft" | "field-dike" | "guide-order" => {
            if a.phase != Phase::Plan { return; }
            if act == "guide-order" && i >= 3 { return; }
            let put_on_map = act == "field-dike" && id == "guide";
            let place = if act == "guide-order" { i as u8 }
                else if put_on_map { 0 } else { a.scene_to as u8 };
            let (order, bank) = if act == "field-dike" {
                if place != 0 || i >= game::SEC_NAMES.len() { return; }
                (game::ORDERS.iter().find(|order| order.id == "dike"), Some(i))
            } else {
                (ui::order_at(place, id), None)
            };
            let Some(order) = order else { return; };
            a.council = None;
            if act == "guide-order" || put_on_map {
                a.neighbors_open = false;
                a.manual_scene = Some(place);
                a.enter_scene(place);
            }
            a.running = false;
            a.draft = Some(ui::Draft::Ordinary { order, bank });
            a.dirty = true;
        }
        "council" => {
            if a.phase != Phase::Plan || i >= SIDES.len() { return; }
            a.running = false;
            a.draft = None;
            a.neighbors_open = false;
            a.council = Some(i);
            a.lead.council = true;
            a.manual_scene = Some(1);
            a.enter_scene(1);
            a.dirty = true;
        }
        // 邻县簿：三家各有来信、关系与上次往来，回信即动朝誉。
        "neighbors" => {
            if a.phase != Phase::Plan { return; }
            a.running = false;
            a.draft = None;
            a.council = None;
            a.neighbors_open = !a.neighbors_open;
            a.dirty = true;
        }
        "nb-init" => {
            if a.phase != Phase::Plan || !a.neighbors_open { return; }
            if let Some(note) = neighbors::initiate(&mut a.city, i) {
                a.say(note);
                a.dirty = true;
            }
        }
        "nb-full" => { if a.phase == Phase::Plan { a.neighbor_answer(i, "全应"); a.dirty = true; } }
        "nb-half" => { if a.phase == Phase::Plan { a.neighbor_answer(i, "半应"); a.dirty = true; } }
        "nb-argue" => { if a.phase == Phase::Plan { a.neighbor_answer(i, "申辩"); a.dirty = true; } }
        "nb-admit" => { if a.phase == Phase::Plan { a.neighbor_answer(i, "认了"); a.dirty = true; } }
        "nb-refuse" => { if a.phase == Phase::Plan { a.neighbor_answer(i, "辞"); a.dirty = true; } }
        "nb-close" => {
            a.neighbors_open = false;
            a.dirty = true;
        }
        // 头七日任务条点一项，直接带去办事的地方；只换景，不替玩家落印。
        "lead-go" => {
            if a.phase != Phase::Plan || a.draft.is_some() || a.council.is_some()
                || (id == "guide" && a.neighbors_open) { return; }
            if id == "guide" && a.guides_first_case() { a.tips.push("arrival-skipped"); }
            a.running = false;
            match i {
                3 | 6 => {
                    a.council = Some(0);
                    a.lead.council = true;
                    a.manual_scene = Some(1);
                    a.enter_scene(1);
                }
                0 if id == "guide" => {
                    a.manual_scene = Some(0);
                    a.enter_scene(0);
                    if let Some(order) = game::ORDERS.iter().find(|order| order.id == "dike") {
                        a.draft = Some(ui::Draft::Ordinary { order, bank: Some(a.city.critical_bank()) });
                    }
                }
                4 if id == "guide" => {
                    a.manual_scene = Some(1);
                    a.enter_scene(1);
                    if let Some(order) = ui::order_at(1, "report") {
                        a.draft = Some(ui::Draft::Ordinary { order, bank: None });
                    }
                }
                1 | 4 | 5 => {
                    a.manual_scene = Some(1);
                    a.enter_scene(1);
                    ui::open_personal(if id == "guide" { if i == 1 { "count" } else { "store" } } else { "" });
                }
                2 => {
                    a.manual_scene = Some(2);
                    a.enter_scene(2);
                    ui::open_personal(if id == "guide" { "visit" } else { "" });
                }
                _ => {
                    a.manual_scene = Some(0);
                    a.enter_scene(0);
                }
            }
            a.dirty = true;
        }
        "labor-reply" => {
            if a.phase != Phase::Plan || !a.council.is_some_and(|side|
                a.city.labor_petition().is_some_and(|u| u.a == side || u.b == side)) { return; }
            let reply = match i {
                0 => game::LaborReply::ReturnToFields,
                1 => game::LaborReply::KeepCrews,
                _ => return,
            };
            let before = folio::Snapshot::take(&a.city);
            match a.city.answer_labor_petition(reply) {
                Ok(note) => {
                    let changes = before.changes(&a.city);
                    a.say_with_changes(note, changes);
                }
                Err(why) => a.say(Msg::new(Kind::Warn, why)),
            }
            a.dirty = true;
        }
        "council-close" => {
            a.council = None;
            a.dirty = true;
        }
        "accord-sign" => {
            if a.phase != Phase::Plan { return; }
            if let Some(side) = a.council {
                let app = &mut *a;
                let before = folio::Snapshot::take(&app.city);
                match app.accords.sign(&mut app.city, side) {
                    Ok(note) => {
                        app.file_detail(folio::Receipt::dispatch("五方立约", folio::Subject::Papers,
                            app.watch.time, "待兑现", &note.text, before.changes(&app.city)));
                        app.say(note);
                    }
                    Err(reason) => app.say(Msg::new(Kind::Warn, reason)),
                }
                a.dirty = true;
            }
        }
        "favor" => {
            if a.phase != Phase::Plan { return; }
            a.running = false;
            let before = folio::Snapshot::take(&a.city);
            match a.city.call_favor(id) {
                Ok(m) => {
                    let receipt = folio::Receipt::dispatch("五方通融", folio::Subject::Papers,
                        a.watch.time, "已办结", &m.text, before.changes(&a.city));
                    a.file_detail(receipt);
                    a.say(m);
                }
                Err(r) => a.say(Msg::new(Kind::Warn, r)),
            }
            a.dirty = true;
        }
        "order-stamp" => {
            if a.phase != Phase::Plan { return; }
            if let Some(draft) = a.draft.take() {
                match draft {
                    ui::Draft::Ordinary { order, bank } => a.dispatch(order.id, bank),
                    ui::Draft::Field(task) => a.dispatch_field(task),
                }
            }
        }
        "order-cancel" => {
            a.draft = None;
            a.dirty = true;
        }
        "strategy-open" => {
            if a.phase != Phase::Plan || !a.strategy_ready() || a.draft.is_some() || a.council.is_some()
                || a.neighbors_open || county_ui::is_open() { return; }
            a.running = false;
            a.pending = Some(&events::STRATEGY_BRIEFING);
            a.phase = Phase::Event;
            a.ev_step = 0;
            a.ev_at = now;
            ui::show_event(&events::STRATEGY_BRIEFING, &a.city, &a.watch, &a.story, 0, &[]);
            a.dirty = true;
        }
        "strategy-close" => {
            if !a.pending.is_some_and(|event| event.id == events::STRATEGY_BRIEFING.id) { return; }
            a.pending = None;
            a.phase = Phase::Plan;
            ui::hide_event();
            a.dirty = true;
        }
        "opt" => {
            if let Some(ev) = a.pending {
                let before = folio::Snapshot::take(&a.city);
                let status;
                let mut note;
                let mut lane = None;
                if i == ev.opts.len() && events::cannot_answer(&a.city, ev, &a.watch) {
                    note = events::defer(&mut a.city,ev);
                    status = "暂缓";
                } else if i < ev.opts.len() && events::option_lack(&a.city, ev, i, &a.watch).is_none() {
                    if let Some((work_lane, hours, name)) = events::work(ev, i) {
                        events::reserve(&mut a.city,&ev.opts[i]);
                        a.watch.issue(work_lane, hours, Work::StoryOrder(ev.id, name, i));
                        note = Msg::new(Kind::Info, format!("{}领差：{name}，约{hours}小时回报。", work_lane.word()));
                        status = "在办";
                        lane = Some(work_lane);
                    } else {
                        note = events::choose(&mut a.city,ev,i);
                        status = "已批";
                    }
                } else { return; }
                if ev.id == events::STRATEGY_BRIEFING.id {
                    note.text.push_str(a.city.strategy_note());
                }
                let changes = before.changes(&a.city);
                let time = a.watch.time;
                let index = a.file(folio::Receipt::event(ev, time, i, status, &note, changes));
                if let Some(lane) = lane { a.watch.link_receipt(lane, index); }
                a.say(note);
                a.pending=None;
                a.draft = None;
                a.phase=Phase::Plan;
                ui::hide_event();
                a.dirty=true;
            }
        }
        "dlgnext" => {
            if a.phase != Phase::Event { return; }
            if let Some(ev) = a.pending {
                let beats = events::beats(ev.id, &a.ev_known);
                let total = beats.len();
                if a.ev_step < total {
                    // 旧存档的 index 0 保留原来的对白游标。
                    let shown = if i == 1 { events::spoken_step(&beats, a.ev_step) } else { a.ev_step };
                    a.ev_step = (shown + 1).min(total);
                    ui::show_event(ev, &a.city, &a.watch, &a.story, a.ev_step, &a.ev_known);
                    a.dirty = true;
                }
            }
        }
        "dlgskip" => {
            if a.phase != Phase::Event { return; }
            if let Some(ev) = a.pending {
                for who in events::speakers(ev.id) {
                    if !a.ev_known.contains(&who) {
                        a.ev_known.push(who);
                    }
                }
                a.ev_step = events::beats(ev.id, &a.ev_known).len();
                ui::show_event(ev, &a.city, &a.watch, &a.story, a.ev_step, &a.ev_known);
                a.dirty = true;
            }
        }
        "cast" => {
            if !id.is_empty() {
                ui::show_cast(id);
            }
        }
        "castclose" => ui::hide_cast(),
        // Older saves may contain these turns from the retired manual overlay.
        "tutopen" if a.replaying => {
            if matches!(a.phase, Phase::Plan | Phase::Intro | Phase::Event) {
                a.running = false;
                a.draft = None;
                a.council = None;
                a.tut = Some(0);
                a.dirty = true;
            }
        }
        "tutnext" => {
            if let Some(step) = a.tut {
                a.tut = (step + 1 < 10).then_some(step + 1);
            }
        }
        "tutdone" => {
            a.tut = None;
        }
        _ => {}
    }
    if let Some((title, funds, receipt_count)) = before {
        let receipt = (a.receipts.len() > receipt_count).then_some(receipt_count);
        a.account_change(title, funds, "", receipt);
    }
    if a.phase == Phase::Plan {
        a.city.check_outcome(false);
        a.finish_if_ended();
    }
}


async fn start() -> App {
    let window = web_sys::window().unwrap();
    let canvas: HtmlCanvasElement = window
        .document()
        .unwrap()
        .get_element_by_id("game")
        .unwrap()
        .dyn_into()
        .unwrap();

    let instance = wgpu::util::new_instance_with_webgpu_detection(wgpu::InstanceDescriptor::new_without_display_handle()).await;
    let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone())).unwrap();
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: Some(&surface), ..Default::default() })
        .await
        .expect("no WebGPU or WebGL 2 adapter");
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            required_limits: wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        })
        .await
        .unwrap();

    let scene = Scene::new(surface, &device, &adapter);
    let seed = (window.performance().map(|p| p.now()).unwrap_or(1.0) as u64) as u32 | 1;
    let last_ms = window.performance().map(|p| p.now()).unwrap_or(0.0);

    App {
        canvas,
        device,
        queue,
        scene,
        t: 0.0,
        last_ms,
        city: City::new(seed),
        seed,
        log: Vec::new(),
        receipts: Vec::new(),
        detail_receipts: Vec::new(),
        accounts: Accounts::default(),
        latest_receipt: None,
        journal: None,
        saved_raw: None,
        written_entries: None,
        replaying: false,
        fired: Vec::new(),
        pending: None,
        phase: Phase::Intro,
        draft: None,
        verification_draft: None,
        proof_trial: None,
        council: None,
        neighbors_open: false,
        dirty: true,
        vis_rain: 0.5,
        vis_water: 0.64,
        flash: 0.0,
        breach_fx: 0.0,
        shake: 0.0,
        caption_until: 0.0,
        ev_at: 0.0,
        watch: Watch::new(),
        desk: Desk::default(),
        desk_intro: DeskIntro::Legacy,
        field_first: false,
        lead: Lead::default(),
        accords: Accords::default(),
        story: Story::default(),
        running: false,
        pace: 0.0,
        vis_light: 0.25,
        vis_boat: 0.0,
        vis_oar: 0.0,
        scene_from: 0.0,
        scene_to: 0.0,
        scene_t: 1.0,
        manual_scene: None,
        tut: None,
        gate: None,
        gate_ready: false,
        ev_step: 0,
        ev_known: Vec::new(),
        cast_seen: Vec::new(),
        tips: Vec::new(),
    }
}

fn main() {
    console_error_panic_hook::set_once();
    wasm_bindgen_futures::spawn_local(async {
        let app = Rc::new(RefCell::new(start().await));
        let trial = web_sys::window().and_then(|window| window.location().search().ok());
        match trial.as_deref() {
            Some("?guide-trial=gate") => app.borrow_mut().start_gate_demo(),
            Some("?guide-trial=river") => app.borrow_mut().start_demo(true),
            Some("?guide-trial=market-proof") => app.borrow_mut().start_verification(verification::Scenario::Market),
            Some("?guide-trial=clinic-proof") => app.borrow_mut().start_verification(verification::Scenario::Clinic),
            Some("?guide-trial=hundred") => {
                app.borrow_mut().start_run(Some(42), true, true, true, true);
            }
            _ => show_title(false, ""),
        }
        { let a = app.borrow(); ui::render(&a.city, &a.watch, &[], false, 0, None, false, &a.accords, None, false, &a.desk); }
        if let Some(panel) = ui::el("county-case") {
            let app = app.clone();
            let on_cancel = Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| {
                e.prevent_default();
                handle(&app, "county-close", "", 0, 0.0);
            });
            let _ = panel.add_event_listener_with_callback("cancel", on_cancel.as_ref().unchecked_ref());
            on_cancel.forget();
        }

        // 点击：按钮都带 data-act。
        {
            let app = app.clone();
            let on_click = Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| {
                let Some(target) = e.target() else { return };
                let Ok(node) = target.dyn_into::<web_sys::Element>() else { return };
                let Ok(Some(a)) = node.closest("[data-act]") else { return };
                let act = a.get_attribute("data-act").unwrap_or_default();
                let id = a.get_attribute("data-id").unwrap_or_default();
                let i = a.get_attribute("data-i").and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let now = web_sys::window()
                    .and_then(|w| w.performance())
                    .map(|p| p.now())
                    .unwrap_or(0.0);
                handle(&app, &act, &id, i, now);
            });
            web_sys::window()
                .unwrap()
                .document()
                .unwrap()
                .add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())
                .unwrap();
            on_click.forget();
        }

        // 空格 / 回车：把对白往下推一拍。焦点在按钮或星图上时不动。
        {
            let app = app.clone();
            let on_key = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |e: web_sys::KeyboardEvent| {
                let key = e.key();
                if key == "Escape" {
                    let pop = web_sys::window()
                        .and_then(|w| w.document())
                        .is_some_and(|d| {
                            let glossary_open = d.get_element_by_id("glossary")
                                .is_some_and(|dialog| dialog.has_attribute("open"));
                            !glossary_open && d.get_element_by_id("cast-pop")
                                .is_some_and(|p| !p.class_list().contains("hidden"))
                        });
                    if pop {
                        ui::hide_cast();
                        e.prevent_default();
                    }
                    return;
                }
                if (key != " " && key != "Enter") || e.repeat() { return; }
                let on_control = e
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    .is_some_and(|n| n.closest("button, a, input, textarea, select").ok().flatten().is_some());
                let read_open = web_sys::window()
                    .and_then(|w| w.document())
                    .is_some_and(|d| {
                        let map = d
                            .get_element_by_id("glossary")
                            .is_some_and(|g| g.has_attribute("open"));
                        let note = d
                            .get_element_by_id("glossary-note")
                            .is_some_and(|n| !n.has_attribute("hidden"));
                        let cast = d
                            .get_element_by_id("cast-pop")
                            .is_some_and(|c| !c.has_attribute("hidden"));
                        map || note || cast
                    });
                if on_control || read_open { return; }
                let event_open = {
                    let a = app.borrow();
                    a.phase == Phase::Event && a.pending.is_some()
                };
                if !event_open { return; }
                e.prevent_default();
                let now = web_sys::window()
                    .and_then(|w| w.performance())
                    .map(|p| p.now())
                    .unwrap_or(0.0);
                handle(&app, "dlgnext", "", 1, now);
            });
            web_sys::window()
                .unwrap()
                .document()
                .unwrap()
                .add_event_listener_with_callback("keydown", on_key.as_ref().unchecked_ref())
                .unwrap();
            on_key.forget();
        }

        let last_raf = Rc::new(RefCell::new(0.0f64));
        let tick = Rc::new(RefCell::new(None::<Closure<dyn FnMut(f64)>>));
        let next = tick.clone();
        let a = app.clone();
        let raf = last_raf.clone();
        *tick.borrow_mut() = Some(Closure::new(move |now_ms: f64| {
            *raf.borrow_mut() = now_ms;
            let mut app = a.borrow_mut();
            let dt = ((now_ms - app.last_ms) / 1000.0).clamp(0.0, 0.1) as f32;
            app.last_ms = now_ms;
            app.frame(dt, now_ms);
            drop(app);
            request_frame(next.borrow().as_ref().unwrap());
        }));
        request_frame(tick.borrow().as_ref().unwrap());
        #[cfg(feature = "campaign-playtest")]
        campaign_playtest::maybe_run(&app);

        // 兜底：WebView 不可见时 rAF 会停，定时器接着画。
        let a = app.clone();
        let raf = last_raf.clone();
        let fallback = Closure::<dyn FnMut()>::new(move || {
            let mut app = a.borrow_mut();
            let now = web_sys::window()
                .and_then(|w| w.performance())
                .map(|p| p.now())
                .unwrap_or(app.last_ms + 33.0);
            if now - *raf.borrow() > 90.0 {
                let dt = ((now - app.last_ms) / 1000.0).clamp(0.0, 0.1) as f32;
                app.last_ms = now;
                app.frame(dt, now);
            }
        });
        web_sys::window()
            .unwrap()
            .set_interval_with_callback_and_timeout_and_arguments_0(fallback.as_ref().unchecked_ref(), 33)
            .unwrap();
        fallback.forget();
    });
}

fn request_frame(tick: &Closure<dyn FnMut(f64)>) {
    web_sys::window().unwrap().request_animation_frame(tick.as_ref().unchecked_ref()).unwrap();
}
