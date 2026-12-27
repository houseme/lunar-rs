#![cfg(feature = "serde")]

use lunar_rs::{EventDayGroup, EventWeekGroup, FetusDay, FetusMonth, PhaseDay, PhenologyDay, RabByungYear, Solar};

#[test]
fn rab_byung_year_preserves_serialized_indices() {
    let input = serde_json::json!({"rab_byung_index": 16, "element_index": 0, "zodiac_index": 4});
    let year: RabByungYear = serde_json::from_value(input.clone()).unwrap();
    assert_eq!(year, RabByungYear::from_year(2024).unwrap());
    assert_eq!(year.year(), 2024);
    assert_eq!(serde_json::to_value(year).unwrap(), input);
}

#[test]
fn affected_types_implement_static_deserialize() {
    fn accepts_static<'de: 'static, T: serde::Deserialize<'de>>() {}
    accepts_static::<FetusDay>();
    accepts_static::<EventWeekGroup>();
}

#[test]
fn static_culture_values_deserialize_and_serialize() {
    let input = r#"{"phase":{"name":"full"},"day_index":2}"#;
    let phase: PhaseDay = serde_json::from_str(input).unwrap();
    assert_eq!(phase.name(), "full");
    assert_eq!(phase.day_index_value(), 2);
    assert_eq!(serde_json::to_value(phase).unwrap(), serde_json::from_str::<serde_json::Value>(input).unwrap());

    let input = r#"{"phenology":{"term":"term","three_hou":"three","wu_hou":"five"},"day_index":1}"#;
    let day: PhenologyDay = serde_json::from_str(input).unwrap();
    assert_eq!(day.name(), "five");
    assert_eq!(serde_json::to_value(day).unwrap(), serde_json::from_str::<serde_json::Value>(input).unwrap());

    let input = r#"{"month_index":0,"position":{"name":"position"}}"#;
    let month: FetusMonth = serde_json::from_str(input).unwrap();
    assert_eq!(month.name(), "position");
    assert_eq!(serde_json::to_value(month).unwrap(), serde_json::from_str::<serde_json::Value>(input).unwrap());
}

#[test]
fn event_groups_deserialize_borrowed_static_text() {
    let input = r#"{"solar":{"year":2026,"month":1,"day":1,"hour":0,"minute":0,"second":0},"events":[{"kind":"SolarFestival","calendar_kind":"Solar","source":"BuiltInFestival","name":{"Static":"New Year"},"solar":{"year":2026,"month":1,"day":1,"hour":0,"minute":0,"second":0},"end_solar":null,"range_kind":"FullDay","detail":null,"priority":1,"source_id":null,"is_observed":false,"is_primary":true,"tags":{"len":1,"items":["solar","","","",""]}}]}"#;
    let group: EventDayGroup = serde_json::from_str(input).unwrap();
    assert_eq!(group.events()[0].name(), "New Year");
    assert_eq!(group.events()[0].tags(), &["solar".to_owned()]);
    assert_eq!(serde_json::to_value(&group).unwrap(), serde_json::from_str::<serde_json::Value>(input).unwrap());

    let week = EventWeekGroup::new(group.solar(), group.solar(), vec![group]);
    assert_eq!(week.days().len(), 1);
}

#[test]
fn event_rejects_invalid_tag_count() {
    let input = r#"{"solar":{"year":2026,"month":1,"day":1,"hour":0,"minute":0,"second":0},"events":[{"kind":"SolarFestival","calendar_kind":"Solar","source":"BuiltInFestival","name":{"Static":"New Year"},"solar":{"year":2026,"month":1,"day":1,"hour":0,"minute":0,"second":0},"end_solar":null,"range_kind":"FullDay","detail":null,"priority":1,"source_id":null,"is_observed":false,"is_primary":true,"tags":{"len":6,"items":["solar","","","",""]}}]}"#;
    assert!(serde_json::from_str::<EventDayGroup>(input).is_err());
}

#[test]
fn owned_calendar_data_deserializes_from_temporary_input() {
    let input = String::from(r#"{"year":2026,"month":1,"day":1,"hour":0,"minute":0,"second":0}"#);
    let solar: Solar = serde_json::from_str(&input).unwrap();
    drop(input);
    assert_eq!(solar.year(), 2026);
}
