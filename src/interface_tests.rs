use crate::events;
use crate::folio;
use crate::game::{City, Kind, Ultimatum, DAYS};
use crate::magistrate::{Desk, Task};
use crate::neighbors::{self, Ask, AskKind};
use crate::story::{self, Story};
use crate::watch::{self, Lane, Watch, Work};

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
