use crate::events;
use crate::folio;
use crate::game::{City, Kind, Ultimatum, DAYS};
use crate::magistrate::{Desk, Task};
use crate::neighbors::{self, Ask, AskKind};
use crate::story::{self, Story};
use crate::watch::{self, Lane, Watch, Work};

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
    assert!(notes.iter().any(|message| message.text.contains("铺面关了一半")));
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
