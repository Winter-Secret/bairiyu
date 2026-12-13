use crate::events;
use crate::folio;
use crate::game::{City, Kind, Ultimatum, DAYS};
use crate::magistrate::{Desk, Task};
use crate::neighbors::{self, Ask, AskKind};
use crate::story::{self, Story};
use crate::watch::{self, Lane, Watch, Work};

#[test]
fn paid_unloading_wages_replace_the_pending_audit_in_place() {
    let mut city = City::new(1841);
    city.day = 6;
    events::choose(&mut city, events::get("estimate"), 1);
    city.day = 15;
    let reply = events::followup(&mut city).unwrap();
    assert_eq!(reply.id, "estimate_debt");
    let mut unpaid = city.clone();
    events::choose(&mut city, reply, 0);
    city.day = 77;
    assert!(events::followup(&mut city).is_none());
    city.day = 78;
    unpaid.day = 78;
    assert_eq!(events::followup(&mut city).map(|event| event.id), Some("audit_paid"));
    assert_eq!(events::followup(&mut unpaid).map(|event| event.id), Some("audit_debt"));
}

#[test]
fn market_and_shelter_warn_from_night_state_even_if_an_event_crossed_the_line() {
    let mut city = City::new(1841);
    city.midseason_relief = false;
    city.civic_pressure = false;
    city.day = 65;
    city.sheltered = 4_000.0;
    city.plague = 14.0;
    city.price = 0.60;
    let (notes, _) = city.settle_day();
    for title in ["病坊人多", "粮价预警"] {
        assert!(notes.iter().any(|message| message.bulletin.is_some_and(|(_, label)| label == title)));
    }
    let (notes, _) = city.settle_day();
    assert!(!notes.iter().any(|message| message.bulletin.is_some_and(|(_, label)|
        matches!(label, "病坊人多" | "粮价预警"))));
}

#[test]
fn sustained_market_shortage_escalates_and_granary_dispatch_breaks_the_chain() {
    fn market() -> City {
        let mut city = City::new(1841);
        city.day = 33;
        city.rain = 0.78;
        city.basin = 3.0;
        city
    }
    fn tick(city: &mut City) -> Vec<&'static str> {
        let (notes, _) = city.settle_day();
        city.day += 1;
        notes.iter().filter_map(|note| note.bulletin.map(|(_, title)| title)).collect()
    }
    let mut untreated = market();
    let mut helped = market();
    let mut first = std::collections::BTreeMap::new();
    let mut acted = false;
    for _ in 0..14 {
        let day = untreated.day;
        for label in tick(&mut untreated) { first.entry(label).or_insert(day); }
        let helped_notes = tick(&mut helped);
        assert!(!helped_notes.contains(&"米行聚众"));
        if helped.market_stock < 3.3 {
            let prior_price = helped.price;
            helped.do_order("granary").unwrap();
            assert!(helped.price < prior_price && helped.market_shortage_nights == 0);
            acted = true;
        }
    }
    assert!(acted);
    assert!(first["粮价预警"] < first["市粮断供"]);
    assert!(first["米价转涨"] < first["米行聚众"]);
    assert!(first["市粮断供"] + 2 <= first["米行聚众"]);
}

#[test]
fn scenario_porridge_relief_expires_without_changing_market_stock() {
    for (id, index, day) in [("standoff_grain", 1, 10), ("kitchens", 0, 16), ("kitchens", 1, 16)] {
        let mut city = City::new(1841);
        city.day = day;
        city.market_stock = 0.25;
        city.price = 0.60;
        let note = events::choose(&mut city, events::get(id), index);
        assert!(note.text.contains("三日"));
        assert_eq!(city.market_stock, 0.25);
        assert_eq!(city.price, 0.60);
        assert_eq!(city.porridge_relief_ends(), day + 3);
        for current in day..day + 3 {
            city.day = current;
            assert!(!City::market_crowd_conditions(3, city.price, city.porridge_relief_active()));
        }
        city.day += 1;
        assert!(City::market_crowd_conditions(3, city.price, city.porridge_relief_active()));
    }
    let mut old = City::new(1841);
    old.scenario_porridge = false;
    events::choose(&mut old, events::get("standoff_grain"), 1);
    assert!(!old.porridge_relief_active());
    let mut city = City::new(1841);
    events::choose(&mut city, events::get("kitchens"), 2);
    assert!(!city.porridge_relief_active());

    let mut untreated = City::new(1841);
    untreated.day = 16;
    untreated.market_stock = 0.25;
    untreated.market_shortage_nights = 2;
    untreated.price = 0.60;
    untreated.flood = 4.0;
    let mut served = untreated.clone();
    events::choose(&mut served, events::get("kitchens"), 0);
    let crowd = |city: &mut City| {
        city.settle_day().0.iter().any(|note| note.bulletin.is_some_and(|(_, label)| label == "米行聚众"))
    };
    assert!(crowd(&mut untreated));
    for day in 16..=18 {
        served.day = day;
        assert!(!crowd(&mut served));
    }
    served.day = 19;
    assert!(crowd(&mut served));
}

#[test]
fn the_granary_scene_reads_local_registration_and_actual_market_supply() {
    let mut city = City::new(1841);
    city.day = 20;
    events::choose(&mut city, events::get("xiangfu_names"), 0);
    city.day = 40;
    let granary = events::get("xiangfu_grain");
    let before = city.morale;
    events::choose(&mut city, granary, 2);
    assert!((city.morale - before - 8.0).abs() < 0.001);
    city.xiangfu_checked = false;
    let before = city.morale;
    events::choose(&mut city, granary, 2);
    assert!((city.morale - before + 1.0).abs() < 0.001);
    city.price = 0.60;
    city.flood = 0.0;
    city.market_stock = crate::game::MARKET_EMPTY_STOCK;
    assert!(!city.indemnity_buys_rice());
    let before = city.morale;
    assert!(events::choose(&mut city, granary, 1).text.contains("一钱也没使出去"));
    assert!((city.morale - before + 3.0).abs() < 0.001);
    city.market_stock = 2.0;
    assert!(events::choose(&mut city, granary, 1).text.contains("提着米"));
    city.precise_story_records = false;
    city.market_stock = crate::game::MARKET_EMPTY_STOCK;
    assert!(city.indemnity_buys_rice());
}

#[test]
fn clinic_counts_intake_against_capacity_and_responds_to_queue_work() {
    let mut city = City::new(1841);
    city.day = 29;
    city.sheltered = 6_200.0;
    city.flood = 4.0;
    let (notes, _) = city.settle_day();
    assert_eq!(city.clinic_new, 27);
    assert_eq!(city.clinic_seen, 8);
    assert_eq!(city.clinic_waiting, 19);
    assert!(notes.iter().any(|msg| msg.bulletin.is_some_and(|(_, label)| label == "病坊人多")));
    city.day += 1;
    city.separate_shelter_queues();
    city.settle_day();
    assert_eq!(city.clinic_new, 14);
    assert_eq!(city.clinic_waiting, 25);
    city.do_order("medicine").unwrap();
    assert_eq!(city.clinic_waiting, 0);
}

#[test]
fn shelter_queues_reduce_additional_exposure_for_three_nights() {
    let mut untreated = City::new(1841);
    let mut ordered = City::new(1841);
    for city in [&mut untreated, &mut ordered] {
        city.sheltered = 3_000.0;
        city.day = 45;
        city.plague = 14.0;
    }
    ordered.separate_shelter_queues();
    for step in 1..=4 {
        untreated.settle_day();
        ordered.settle_day();
        assert!((untreated.plague - ordered.plague - 0.4 * f64::from(step.min(3))).abs() < 1e-8);
        untreated.day += 1;
        ordered.day += 1;
    }
}

#[test]
fn crowded_relief_can_reach_the_severe_outbreak_and_medicine_can_reverse_it() {
    let mut city = City::new(1841);
    city.day = 30;
    city.plague = 46.0;
    city.sheltered = 4_000.0;
    city.flood = 4.0;
    city.shift_fac("流民", -30.0);
    let mut watch = Watch::new();
    let before = city.dead;
    for _ in 0..3 {
        let order = city.issue_order("porridge", None).unwrap();
        let spec = watch::spec("porridge");
        watch.issue(spec.lane, spec.hours, Work::Order(order));
        for _ in 0..spec.hours {
            for job in watch.tick() {
                if let Work::Order(ticket) = job.work { city.finish_order(ticket); }
            }
        }
    }
    assert!(city.plague > 60.0);
    let (notes, _) = city.settle_day();
    assert!(notes.iter().any(|message| message.bulletin.is_some_and(|(_, title)| title == "疫势及市")));
    assert!(city.dead > before);
    city.day += 1;
    city.begin_day();
    city.do_order("medicine").unwrap();
    assert!(city.plague < 48.0);
}

#[test]
fn repeated_purchase_can_trigger_price_based_crowds_in_an_older_save() {
    let mut city = City::new(1841);
    city.midseason_relief = false;
    city.civic_pressure = false;
    city.price = 0.71;
    city.day = 48;
    city.shift_fac("流民", -12.0);
    let mut watch = Watch::new();
    for _ in 0..2 {
        let order = city.issue_order("buygrain", None).unwrap();
        let spec = watch::spec("buygrain");
        watch.issue(spec.lane, spec.hours, Work::Order(order));
        for _ in 0..spec.hours {
            for job in watch.tick() {
                if let Work::Order(ticket) = job.work { city.finish_order(ticket); }
            }
        }
    }
    assert!(city.price > 0.78);
    city.flood = 3.0;
    let (notes, _) = city.settle_day();
    assert!(notes.iter().any(|message| message.text.contains("米价过了八钱")));
}

#[test]
fn an_underfed_shelter_can_force_a_relief_petition_at_an_ordinary_price() {
    let mut city = City::new(1841);
    city.day = 28;
    city.sheltered = 3_000.0;
    city.grain = 1_200.0;
    city.price = 0.55;
    city.tick_politics();
    let petition = city.polity.ultimatum.unwrap();
    assert_eq!(petition.kind, 2);
    city.day = petition.due;
    let grain = city.grain;
    assert!(city.tick_politics().iter().any(|msg| msg.text.contains("粮行后门被撞开")));
    assert!(city.grain < grain);
}

#[test]
fn same_day_crest_keeps_each_unarrived_pulse_in_the_forecast() {
    let mut city = City::new(1841);
    city.day = 7;
    city.begin_day();
    city.fresh_report();
    let plan = city.crests.clone();
    assert_eq!(plan.iter().map(|pulse| pulse.0).collect::<Vec<_>>(), [7, 16]);
    let before = city.crest_outlook(6).unwrap();
    assert_eq!((before.days, before.peak_in), (0, 0));
    assert!((before.rise - (plan[0].1 + plan[1].1)).abs() < 1e-9);
    assert!(city.water_hour(7).unwrap().1);
    let between = city.crest_outlook(7).unwrap();
    assert_eq!(between.days, 0);
    assert!((between.rise - plan[1].1).abs() < 1e-9);
    assert!(city.water_hour(16).unwrap().1);
    assert_eq!(city.crest_outlook(16).unwrap().days, 13);
    // 来信日期仍按原有规则，确保已有存档可重演。
    assert!(!city.neighbor_peak_close());
}

#[test]
fn relief_estimate_matches_award_and_the_next_available_day() {
    let mut city = City::new(1841);
    city.court = 45.0;
    city.day = 11;
    assert_eq!(city.relief_eligible_day(), 12);
    assert_eq!(city.can_order("relief"), Err("未到请赈之期"));
    city.day = 12;
    city.court = 44.0;
    assert_eq!(city.can_order("relief"), Err("朝誉不足四十五，奏疏难达"));
    for (fame, grain, silver) in [(45.0, 720.0, 304.0), (59.9, 720.0, 304.0), (60.0, 900.0, 380.0), (64.9, 900.0, 380.0), (65.0, 1125.0, 475.0)] {
        let mut city = City::new(1841);
        city.day = 12;
        city.court = fame;
        let estimate = crate::game::relief_amount(fame);
        assert_eq!((estimate.0, estimate.1), (grain, silver));
        let ticket = city.issue_order("relief", None).unwrap();
        let before = (city.grain, city.silver);
        city.finish_order(ticket);
        assert_eq!((city.grain - before.0, city.silver - before.1, city.court), (grain, silver, fame - 9.0));
        assert_eq!(city.relief_eligible_day(), 24);
    }
}

#[test]
fn shelter_report_explains_the_actual_signals_that_unlock_dispatches() {
    let mut city = City::new(1841);
    let mut desk = Desk::default();
    city.morale = 55.0;
    city.plague = 7.0;
    assert_eq!(city.sheltered, 0.0);
    let visit = desk.finish(Task::VisitShelter, &mut city, 7);
    assert!(visit.text.contains("民心走低") && visit.text.contains("疫势已到七"));
    assert!(!visit.text.contains("漏领") && !visit.text.contains("拥挤"));
    assert!(desk.unavailable(Task::ServePorridge, &city).is_none());
    assert!(desk.unavailable(Task::SplitQueue, &city).is_none());
    let split = desk.finish(Task::SplitQueue, &mut city, 9);
    assert_eq!(city.plague, 4.0);
    assert!(split.text.contains("疫势 −3"));
}

#[test]
fn dredging_charges_crew_and_waits_for_the_water_effect() {
    let mut city = City::new(1841);
    let mut watch = Watch::new();
    let event = events::get("oldman");
    let (lane, hours, name) = events::work(event, 0).unwrap();
    assert_eq!((lane, hours), (Lane::Dike, 72));
    let (crew, water) = (city.labor, city.water);
    events::reserve(&mut city, &event.opts[0]);
    watch.issue(lane, hours, Work::StoryOrder(event.id, name, 0));
    assert_eq!((city.labor, city.water), (crew - 26.0, water));
    assert_eq!(watch.occupied_crew(), 26.0);
    assert!(events::option_lack(&city, event, 0, &watch).is_some());
    for _ in 1..hours { assert!(watch.tick().is_empty()); }
    assert_eq!(watch.tick().len(), 1);
    events::complete_reserved(&mut city, event, 0);
    assert_eq!(city.labor, crew - 26.0);
    assert!((city.water - (water - 0.30)).abs() < 0.000001);
}

#[test]
fn occupied_workers_are_excluded_at_the_next_muster() {
    let mut city = City::new(1841);
    let mut watch = Watch { time: 23, jobs: Vec::new() };
    let ticket = city.issue_order("relocate", None).unwrap();
    watch.issue(Lane::Boat, watch::spec("relocate").hours, Work::Order(ticket));
    assert!(watch.tick().is_empty());
    let (_, withheld) = city.settle_day();
    let base = (34.0 + city.pop / city.pop0 * 14.0 + city.morale * 0.12).round();
    city.advance_day(withheld, watch.occupied_crew(), 0.0);
    assert!(watch.busy(Lane::Boat));
    assert_eq!(city.labor, (base - withheld - 26.0).max(0.0));
}

#[test]
fn refugees_wait_for_the_shared_ferry_and_land_only_at_completion() {
    let mut city = City::new(1841);
    let mut watch = Watch::new();
    city.neighbors.list[2].ask = Some(Ask { kind: AskKind::Refugee, due: 7 });
    let ticket = city.issue_order("buyfascines", None).unwrap();
    watch.issue(Lane::Boat, 1, Work::Order(ticket));
    let original = (city.pop, city.grain);
    assert!(neighbors::send(&mut city, &mut watch, 2, false).is_err());
    assert_eq!((city.pop, city.grain), original);
    for job in watch.tick() {
        if let Work::Order(ticket) = job.work { city.finish_order(ticket); }
    }
    let (_, lane) = neighbors::send(&mut city, &mut watch, 2, false).unwrap();
    assert_eq!(lane, Some(Lane::Boat));
    assert_eq!((city.pop, city.grain), (original.0, original.1 - 500.0));
    for _ in 0..5 { assert!(watch.tick().is_empty()); }
    let job = watch.tick().pop().unwrap();
    let Work::NeighborAid(aid) = job.work else { panic!("wrong scheduled job"); };
    neighbors::finish(&mut city, aid);
    assert_eq!((city.pop, city.grain), (original.0 + 1200.0, original.1 - 500.0));
    assert_eq!(city.last_porridge, city.day);
}

#[test]
fn historical_activity_responds_to_field_conditions_and_does_not_repeat() {
    let mut city = City::new(1841);
    city.neighbors.enable_historical();
    let next = city.neighbors.list[2].next;
    assert!(crate::neighbor_cases::trigger(&city, 2, next, false).is_none());
    city.flood = 1.5;
    city.day = next;
    assert!(neighbors::requestable(&city, 2));
    neighbors::initiate(&mut city, 2).unwrap();
    assert_eq!(city.neighbors.list[2].ask.unwrap().kind as u8, AskKind::Haul as u8);
    let mut watch = Watch { time: (next - 1) * 24 + 6, jobs: Vec::new() };
    let (_, lane) = neighbors::send(&mut city, &mut watch, 2, false).unwrap();
    assert_eq!(lane, Some(Lane::Dike));
    assert_eq!(city.flood, 1.5);
    let ready = (0..10).flat_map(|_| watch.tick()).next().unwrap();
    let Work::NeighborAid(aid) = ready.work else { panic!("expected neighbor work"); };
    neighbors::finish(&mut city, aid);
    assert!((city.flood - 0.1).abs() < 0.00001);
    city.flood = 1.5;
    assert!(crate::neighbor_cases::trigger(&city, 2, next + 5, true).is_none());
}

#[test]
fn historical_relief_at_the_border_leaves_urban_population_unchanged() {
    let mut city = City::new(1841);
    city.neighbors.enable_historical();
    city.neighbors.list[2].ask = Some(Ask { kind: AskKind::Refugee, due: 7 });
    let mut watch = Watch::new();
    let before = (city.pop, city.grain, city.plague);
    let (_, lane) = neighbors::send(&mut city, &mut watch, 2, true).unwrap();
    assert_eq!(lane, Some(Lane::Office));
    assert_eq!(city.grain, before.1 - 260.0);
    let ready = (0..6).flat_map(|_| watch.tick()).next().unwrap();
    let Work::NeighborAid(aid) = ready.work else { panic!("expected neighbor work"); };
    neighbors::finish(&mut city, aid);
    assert_eq!((city.pop, city.plague), (before.0, before.2));
    assert!(city.neighbors.list[2].promise.is_none());
}

#[test]
fn historical_shared_survey_shortens_the_later_rescue_route() {
    let mut city = City::new(1841);
    city.neighbors.enable_historical();
    let work = |city: &City| neighbors::Aid::new(city, 0, AskKind::Boat, false).work().unwrap();
    assert_eq!(work(&city).1, 8);
    let survey = neighbors::Aid::new(&city, 0, AskKind::Water, false);
    neighbors::finish(&mut city, survey);
    assert_eq!(work(&city).1, 6);
    assert!(city.report > 0);
}

#[test]
fn county_gate_seal_does_not_close_other_city_entries() {
    let mut city = City::new(1841);
    city.day = 14;
    let mut watch = Watch { time: 13 * 24 + 6, jobs: Vec::new() };
    let mut story = Story::default();
    story.tick(&mut city, watch.time);
    let case = story::find(3).unwrap();
    story.inspect(case);
    story.start(case, 0, &mut city, &mut watch).unwrap();
    for _ in 0..2 {
        for job in watch.tick() {
            if let Work::CountyCase(id, index) = job.work { story.finish(id, index, &mut city, true); }
        }
    }
    assert!(city.south_gate_sealed);
    assert_eq!(city.admission_closed_until, 0);
    city.close_admissions(3);
    events::choose(&mut city, events::get("refugees"), 0);
    assert!(city.south_gate_sealed);
    assert_eq!(city.admission_closed_until, 0);
}

#[test]
fn voluntary_departures_only_debit_the_resident_count() {
    let mut city = City::new(1841);
    let before = (city.pop, city.dead);
    events::choose(&mut city, events::get("ev_crowded"), 1);
    assert_eq!((city.pop, city.dead, city.departed), (before.0 - 900.0, before.1, 900.0));
    events::choose(&mut city, events::get("farmer_flee"), 1);
    assert_eq!((city.pop, city.dead, city.departed), (before.0 - 1100.0, before.1, 1100.0));
}

#[test]
fn serving_porridge_in_person_satisfies_the_same_pledge_as_a_dispatch() {
    let mut city = City::new(1841);
    city.day = 20;
    city.price = 0.85;
    city.sheltered = 150.0;
    city.polity.ultimatum = Some(Ultimatum { a: 3, b: 2, kind: 2, formed: 18, due: 20 });
    let mut desk = Desk::default();
    desk.finish(Task::VisitShelter, &mut city, 19 * 24 + 7);
    desk.begin(Task::ServePorridge, &mut city).unwrap();
    assert!(desk.finish(Task::ServePorridge, &mut city, 19 * 24 + 8).kind == Kind::Good);
    let grain = city.grain;
    city.tick_politics();
    assert_eq!(city.grain, grain);
    assert!(city.polity.ultimatum.is_none());
}

#[test]
fn repair_changes_only_the_northern_levee_and_reduces_its_risk() {
    let mut city = City::new(1841);
    let event = events::get("crack");
    events::arrive(&mut city, event);
    let before = city.sections;
    events::reserve(&mut city, &event.opts[0]);
    events::complete_reserved(&mut city, event, 0);
    assert!(city.sections[1].hazard < before[1].hazard);
    assert!(city.sections[1].dike > before[1].dike);
    for i in [0, 2, 3] {
        assert_eq!((city.sections[i].dike, city.sections[i].hazard), (before[i].dike, before[i].hazard));
    }
}

#[test]
fn earlier_crack_repair_cannot_treat_an_open_breach_as_completed() {
    let mut city = City::new(1841);
    let event = events::get("crack");
    events::arrive(&mut city, event);
    events::reserve(&mut city, &event.opts[0]);
    city.breach = 1;
    city.breach_sec = 1;
    let before = city.sections[1];
    let receipt = events::complete_reserved(&mut city, event, 0);
    assert!(receipt.kind == Kind::Warn);
    assert_eq!(city.sections[1].dike, before.dike);
    assert_eq!(city.sections[1].hazard, before.hazard);
}

#[test]
fn midnight_outcome_accounts_for_due_letters_without_advancing_a_failed_run() {
    let mut city = City::new(1841);
    city.day = 22;
    city.ap = 0;
    city.neighbors.list[1].ask = Some(Ask { kind: AskKind::Corvee, due: 23 });
    city.court = 18.0;
    city.settle_day();
    neighbors::tick_at(&mut city, 23, true);
    assert!(city.court < 15.0);
    city.check_outcome(false);
    assert_eq!(city.ending.unwrap().title, "罢官");
    assert_eq!((city.day, city.ap), (22, 0));
    let mut city = City::new(1841);
    city.day = DAYS;
    city.end_day();
    assert!(city.ending.is_some_and(|e| e.win));
    assert_eq!(city.day, DAYS);
}

#[test]
fn counting_dispatched_crew_and_its_return_can_be_shown_on_one_receipt() {
    let (mut story, mut city, mut watch) = (Story::default(), City::new(1841), Watch::new());
    story.tick(&mut city, watch.time);
    let case = story::find(1).unwrap();
    let before = folio::Snapshot::take(&city);
    let time = watch.time;
    story.start(case, 1, &mut city, &mut watch).unwrap();
    let issued = before.changes(&city);
    let before = folio::Snapshot::take(&city);
    let result = story.finish(case.id, 1, &mut city, true);
    let receipt = folio::Receipt {
        title: case.title, plate: folio::case(case.id, case.exhibit), time: time + 3,
        decision: Some(case.options[1].label), status: "已验", note: result.text,
        changes: before.changes(&city), dispatched: Some((time, issued)), source: "", case_id: Some(case.id),
    };
    let rendered = folio::receipt(&receipt, true, 0, "");
    for label in ["发差", "−20 两", "−3 人", "+3 人"] { assert!(rendered.contains(label)); }
}


#[test]
fn wet_shelters_can_cost_workers_without_a_flood_and_queue_work_prevents_it() {
    let mut untreated = City::new(42);
    untreated.day = 33;
    untreated.rain = 0.74;
    untreated.basin = 2.0;
    let mut orderly = untreated.clone();
    orderly.separate_shelter_queues();

    let (news, absent) = untreated.settle_day();
    assert!(news.iter().all(|message| message.bulletin.map(|(_, label)| label) != Some("病坊拖累点役")));
    assert_eq!(absent, 0.0);
    assert!(untreated.clinic_waiting > orderly.clinic_waiting);
    orderly.settle_day();
    assert!(untreated.clinic_waiting > orderly.clinic_waiting);
    untreated.clinic_waiting = 17;
    let (news, absent) = untreated.settle_day();
    assert!(absent >= 4.0);
    assert!(news.iter().any(|message| message.bulletin.map(|(_, label)| label) == Some("病坊拖累点役")));
    assert_eq!(untreated.flood, 0.0);
}

#[test]
fn grain_contract_delivers_market_stock_and_lowers_the_price_only_on_return() {
    let mut city = City::new(42);
    city.day = 39;
    city.rain = 0.75;
    city.basin = 2.0;
    city.market_stock = 2.0;
    city.price = 0.60;
    let mut accord = crate::accord::Accords::default();
    accord.sign(&mut city, 2).unwrap();
    let order = city.issue_order("buygrain", None).unwrap();
    assert_eq!(city.market_stock, 2.0);
    let initial_grain = city.grain;
    city.finish_order(order);
    let unaccompanied_price = city.price;
    assert_eq!(city.grain, initial_grain + 2200.0);
    assert_eq!(city.market_stock, 2.0);
    assert!(accord.completed(&mut city, Work::Order(order), Kind::Good).is_some());
    assert_eq!(city.market_stock, 5.5);
    assert!(city.price < unaccompanied_price);
    assert!(city.nightly_tax(city.day, false, 0.0, city.price, city.market_stock)
        > city.nightly_tax(city.day, false, 0.0, unaccompanied_price, 2.0));
    assert!(accord.completed(&mut city, Work::Order(order), Kind::Good).is_none());
}

#[test]
fn tribute_no_longer_restores_a_full_relief_deduction_in_new_campaigns() {
    for (current, expected_court) in [(true, 62.0), (false, 65.0)] {
        let mut city = City::new(42);
        city.river_relief_balance = current;
        city.day = city.relief_eligible_day();
        city.court = 65.0;
        let initial = (city.silver, city.grain, city.morale);
        city.do_order("relief").unwrap();
        assert_eq!(city.court, 56.0);
        city.do_order("tribute").unwrap();
        assert_eq!((city.silver - initial.0, city.grain - initial.1, city.morale - initial.2), (475.0, 225.0, -1.0));
        assert_eq!(city.court, expected_court);
        assert!(city.can_order("relief").is_err());
    }
}

#[test]
fn new_near_crest_risk_joins_overtopping_without_a_step() {
    let mut city = City::new(42);
    let bank = 2;
    city.sections[bank].wet = 100.0;
    city.sections[bank].hazard = 0.5;
    let pressure = city.pressure(bank);
    city.sections[bank].dike = pressure + 0.15;
    let outer = city.bank_breach_risk_today(bank);
    city.sections[bank].dike = pressure + 0.05;
    assert!(city.bank_breach_risk_today(bank) > outer);
    city.sections[bank].dike = pressure;
    assert!((city.bank_breach_risk_today(bank) - 0.20).abs() < 1e-10);
    city.sections[bank].dike = pressure - 0.000001;
    assert!((city.bank_breach_risk_today(bank) - 0.20).abs() < 0.000001);
    city.river_relief_balance = false;
    city.sections[bank].dike = pressure;
    assert!((city.bank_breach_risk_today(bank) - 0.00858).abs() < 1e-10);
}

#[test]
fn very_high_rice_prices_add_pressure_only_in_the_new_livelihood_rules() {
    let mut city = City::new(42);
    assert!((city.market_hardship(0.70, 3.0) - 1.0).abs() < 1e-9);
    assert!((city.market_hardship(0.80, 3.0) - 1.125).abs() < 1e-9);
    assert_eq!(city.market_hardship(0.90, 3.0), 1.25);
    let from_new = city.nightly_tax(city.day, false, 0.0, 0.90, 3.0);
    city.livelihood_balance = false;
    assert_eq!(city.market_hardship(0.90, 3.0), 1.0);
    let from_old = city.nightly_tax(city.day, false, 0.0, 0.90, 3.0);
    assert!((from_new / from_old - 0.70 / 0.76).abs() < 1e-9);
}

#[test]
fn high_warehouse_keeps_the_starting_rules_capacity_and_releases_the_stock() {
    for (new, loads) in [(false, 2), (true, 6)] {
        let mut city = City::new(42);
        city.livelihood_balance = new;
        let mut desk = Desk::default();
        desk.counted = city.day;
        for _ in 0..loads {
            assert_eq!(desk.unavailable(Task::StoreGrain, &city), None);
            desk.finish(Task::StoreGrain, &mut city, 8);
        }
        assert_eq!(desk.reserve, f64::from(loads) * 300.0);
        assert_eq!(desk.unavailable(Task::StoreGrain, &city), Some("高仓存满"));
        let main = city.grain;
        desk.finish(Task::OpenReserve, &mut city, 9);
        assert_eq!(desk.reserve, 0.0);
        assert_eq!(city.grain - main, f64::from(loads) * 300.0);
    }
}

#[test]
fn an_outbreak_at_57_hits_the_market_only_under_the_new_threshold() {
    for (new, expected_notice) in [(false, false), (true, true)] {
        let mut city = City::new(42);
        city.day = 33;
        city.plague = 57.0;
        city.livelihood_balance = new;
        let (notes, _) = city.settle_day();
        assert!(city.plague > 55.0 && city.plague < 60.0);
        let notice = notes.iter().any(|message| message.bulletin.is_some_and(|(_, title)| title == "疫势及市"));
        assert_eq!(notice, expected_notice);
    }
}

#[test]
fn bank_risk_sees_a_moderate_hidden_risk_even_with_six_chi_of_clearance() {
    let mut city = City::new(42);
    let index = 2;
    city.sections[index].hazard = 0.5;
    city.sections[index].wet = 50.0;
    city.sections[index].dike = city.pressure(index) + 0.6;
    assert!(city.bank_risk(index) == crate::game::BankRisk::Medium);
    assert_eq!(city.bank_hazard_grade(index), "重");
    assert!(city.bank_head_components(index).contains("河段偏差 -0.10 丈"));
}

#[test]
fn night_diagnostics_record_actual_wear_and_the_clinic_increase() {
    let mut city = City::new(42);
    city.day = 33;
    city.rain = 0.7;
    city.strategy = 3;
    city.sections[0].wet = 40.0;
    city.flood = 1.0;
    city.sheltered = 4_900.0;
    city.clinic_waiting = 26;
    city.clinic_overload_nights = 1;
    city.plague = 30.0;
    let before_height = city.sections[0].dike;
    let expected_wear = (0.005 + 0.008 * 0.7 + 0.00025 * 40.9) * 0.88;
    let exposure = city.plague_night_change(city.day, true, false, false);
    city.settle_day();
    assert!((city.dike_wear_last.unwrap()[0] - expected_wear).abs() < 1e-9);
    assert!((city.dike_wear_last.unwrap()[0] - (before_height - city.sections[0].dike)).abs() < 1e-9);
    let extra = City::clinic_pressure(city.clinic_waiting, city.clinic_overload_nights);
    assert!((city.plague - (30.0 + exposure + extra)).abs() < 1e-9);
    assert_eq!(city.flood, 0.0);
    assert!(city.plague_last.contains("街巷积水 +1.10") && city.plague_last.contains("候诊积压 +"));
}

#[test]
fn eastern_breach_notice_keeps_the_pre_failure_condition_and_price_effect() {
    let mut city = City::new(42);
    city.water = 9.8;
    for (index, bank) in city.sections.iter_mut().enumerate() {
        bank.dike = if index == 2 { 4.0 } else { 100.0 };
        bank.hazard = if index == 2 { 0.55 } else { 0.0 };
        bank.wet = if index == 2 { 74.0 } else { 0.0 };
    }
    city.price = 0.50;
    let notice = (0..2000).find_map(|_| city.river_risk().into_iter().next()).unwrap();
    assert_eq!(city.breach_sec, 2);
    assert_eq!(city.sections[2].hazard, 0.0);
    assert!(notice.text.contains("浸透 74／100，暗患重") && notice.text.contains("0.500 变为 0.550"));
}

#[test]
fn labor_petition_formed_by_regular_drafts_can_send_a_crew_back_to_the_fields() {
    let mut city = City::new(1841);
    city.day = 12;
    city.do_order("conscript").unwrap();
    city.do_order("conscript").unwrap();
    assert!(city.fac("河工") >= 58.0 && city.fac("农户") < 52.0);
    assert!(city.tick_politics().iter().any(|note| note.text.contains("王里正把各村出役的名册")));
    let terms = city.labor_petition().unwrap();
    let before = (city.labor, city.fac("农户"), city.ap, city.gift_day[terms.a]);
    city.answer_labor_petition(crate::game::LaborReply::ReturnToFields).unwrap();
    assert_eq!((city.labor, city.fac("农户"), city.ap, city.gift_day[terms.a]),
        (before.0 - 12.0, before.1 + 6.0, before.2, before.3));
    assert!(city.answer_labor_petition(crate::game::LaborReply::KeepCrews).is_err());

    let mut comparison = city.clone();
    comparison.polity.labor_reply = None;
    city.advance_day(0.0, 0.0, 0.0);
    comparison.advance_day(0.0, 0.0, 0.0);
    assert_eq!(comparison.labor - city.labor, 12.0);

    city.day = terms.due;
    city.labor = 26.0;
    assert!(city.tick_politics().iter().any(|note| note.text.contains("赶上了农事")));
    assert!(city.polity.ultimatum.is_none());
    assert_eq!(city.field_leave_on(terms.due), 0.0);
}

#[test]
fn holding_the_crew_preserves_labor_and_the_old_save_does_not_need_an_answer() {
    let mut city = City::new(42);
    city.day = 14;
    city.polity.ultimatum = Some(Ultimatum { a: 1, b: 4, kind: 1, formed: 12, due: 15 });
    city.last_conscript = 12;
    city.labor = 11.0;
    assert!(city.answer_labor_petition(crate::game::LaborReply::ReturnToFields).is_err());
    let trust = city.fac("农户");
    city.answer_labor_petition(crate::game::LaborReply::KeepCrews).unwrap();
    assert_eq!((city.labor, city.fac("农户"), city.field_leave_on(15)), (11.0, trust - 6.0, 0.0));
    city.advance_day(0.0, 0.0, 0.0);
    assert!(city.tick_politics().iter().any(|note| note.text.contains("原册留足了人")));

    let mut unanswered = City::new(42);
    unanswered.day = 15;
    unanswered.polity.ultimatum = Some(Ultimatum { a: 1, b: 4, kind: 1, formed: 12, due: 15 });
    unanswered.last_conscript = 12;
    unanswered.labor = 30.0;
    let mut legacy = unanswered.clone();
    legacy.labor_petitions = false;
    assert!(legacy.labor_petition().is_none());
    assert!(legacy.tick_politics().iter().any(|note| note.text.contains("村里也没再被点役")));
    assert!(unanswered.tick_politics().iter().any(|note| note.text.contains("点役册未回批")));
    assert_eq!(unanswered.polity.work_slow, 18);
}

#[test]
fn second_draft_explains_the_first_petition_night_and_gives_the_old_rule() {
    let mut city = City::new(42);
    city.day = 7;
    city.do_order("conscript").unwrap();
    let note = city.do_order("conscript").unwrap().text;
    assert!(note.contains("第 13 天 00:00") && note.contains("第 12 天夜结"));
    assert!(note.contains("农户信任 44.0") && note.contains("仍在八日内"));
    assert!(city.coalition_candidate(7).is_none());
    assert_eq!(city.coalition_candidate(12), Some((1, 4, 1)));

    city.labor_petitions = false;
    assert!(city.coalition_candidate(12).is_none());
    assert!(city.conscription_outlook().contains("旧局须河工信任低于 58，眼下 62.0"));

    city.labor_petitions = true;
    city.factions[1].value = 55.0;
    assert!(city.conscription_outlook().contains("农户信任 55.0（还须低于 52）"));
    city.polity.next_check = 19;
    assert!(city.conscription_outlook().contains("第 20 天 00:00"));
    assert!(city.conscription_outlook().contains("还须低于 58，或最近一次征夫在八日内"));
}

#[test]
fn tilt_forecast_distinguishes_nightly_loss_from_the_conflict_pair() {
    let mut city = City::new(42);
    city.day = 7;
    for (faction, value) in city.factions.iter_mut().zip([72.0, 40.0, 30.0, 38.0, 70.0]) {
        faction.value = value;
    }
    let (top, low, spread, loss, trust_loss) = city.projected_tilt();
    assert_eq!((top, low), (0, 2));
    assert!((spread - 41.706).abs() < 1e-9 && (loss - 0.23706).abs() < 1e-9);
    assert_eq!(trust_loss, 0.08);
    assert_eq!(city.power_pair().map(|(a, b, _)| (a, b)), Some((0, 3)));
    assert!(events::power_event(&city, &[]).is_none());
    let (night, _) = city.settle_day();
    assert!(night.iter().any(|m| m.text.contains("势倾项扣民心 0.24 点、弱方信任 0.08 点")));
}

#[test]
fn aid_after_conscription_accounts_for_patrons_the_river_shift_and_the_night_budget() {
    use crate::risk::{Action, politics};

    let mut city = City::new(42);
    city.day = 7;
    city.do_order("conscript").unwrap();
    city.do_order("conscript").unwrap();
    city.labor = 4.0;
    city.grain = 1450.0;
    let mut watch = Watch::new();
    watch.time = 6 * 24 + 10;
    let mut accords = crate::accord::Accords::default();
    let repair = politics::before_petition(&city, &watch, &accords).unwrap();
    assert_eq!(repair.due, 12 * 24);
    assert!(matches!(repair.recommended().unwrap().action, Some(Action::Council(1))));
    assert!(repair.steps[0].effect.contains("44.0 → 51.0"));
    assert!(repair.steps[1].status.contains("今夜口粮会少"));

    accords.sign(&mut city, 1).unwrap();
    let fresh = politics::before_petition(&city, &watch, &accords).unwrap();
    assert!(matches!(fresh.recommended().unwrap().action, Some(Action::Order("inspect", 0))));
    let patrol = city.issue_order("inspect", None).unwrap();
    watch.issue(Lane::Dike, 2, Work::Order(patrol));
    let pending = politics::before_petition(&city, &watch, &accords).unwrap();
    assert!(pending.steps[0].status.contains("已发差"));
    assert!(pending.steps[0].action.is_none());

    city.day = 12;
    city.ap = 0;
    watch.time = 12 * 24 - 1;
    watch.jobs.clear();
    let late = politics::before_petition(&city, &watch, &accords).unwrap();
    assert!(late.steps[1].status.contains("赶不上这次检查"));
}

#[test]
fn an_open_labor_petition_distinguishes_a_short_roster_from_too_little_time() {
    use crate::risk::{Action, politics};

    let mut city = City::new(42);
    city.day = 15;
    city.last_conscript = 12;
    city.labor = 24.0;
    city.polity.ultimatum = Some(Ultimatum { a: 1, b: 4, kind: 1, formed: 12, due: 15 });
    let mut watch = Watch::new();
    watch.time = 15 * 24 - 3;
    let plan = politics::petition(&city, &watch).unwrap();
    assert!(plan.recommended().unwrap().title.contains("通融"));
    assert!(plan.steps[0].status.contains("余 12 人"));
    city.call_favor("农户").unwrap();
    let plan = politics::petition(&city, &watch).unwrap();
    assert!(matches!(plan.recommended().unwrap().action, Some(Action::Council(1))));
    city.answer_labor_petition(crate::game::LaborReply::ReturnToFields).unwrap();

    let ticket = city.issue_order("conscript", None).unwrap();
    watch.issue(Lane::Office, 2, Work::Order(ticket));
    let plan = politics::petition(&city, &watch).unwrap();
    assert!(plan.summary.contains("第 18 日才满三日"));
    assert!(plan.recommended().is_none());
}
