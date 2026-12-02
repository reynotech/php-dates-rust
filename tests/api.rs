//! What was added after 0.2.0.

use php_dates::{
    DateConfig, Kind, PhpDatePattern, PhpDateTime, Zone,
    jiff::{civil::date, tz::Disambiguation},
};
use serde_json::json;

fn zone(name: &str) -> Zone {
    Zone::parse(name).unwrap()
}

/// PD-02. When the zone is not in the value, PHP takes the second of a repeated hour if the clocks go back to UTC+0 or
/// ahead of it, and the first behind it; here the first is the default and the second can be asked for.
#[test]
fn a_repeated_hour_can_be_the_first_the_second_or_an_error() {
    let cases = [
        ("Europe/Madrid", date(2026, 10, 25).at(2, 30, 0, 0), 7200, 3600),
        ("Europe/London", date(2026, 10, 25).at(1, 30, 0, 0), 3600, 0),
        ("Australia/Sydney", date(2026, 4, 5).at(2, 30, 0, 0), 39_600, 36_000),
        ("Australia/Lord_Howe", date(2026, 4, 5).at(1, 45, 0, 0), 39_600, 37_800),
        ("America/Matamoros", date(2026, 11, 1).at(1, 30, 0, 0), -18_000, -21_600),
    ];
    let pattern = PhpDatePattern::compile("!Y-m-d H:i").unwrap();
    for (name, local, first, second) in cases {
        let offset = |disambiguation| {
            PhpDateTime::new_with(local, zone(name), disambiguation).map(|date| date.offset_seconds()).ok()
        };
        assert_eq!(PhpDateTime::new(local, zone(name)).unwrap().offset_seconds(), first, "{name}");
        assert_eq!(offset(Disambiguation::Earlier), Some(first), "{name}");
        assert_eq!(offset(Disambiguation::Later), Some(second), "{name}");
        assert_eq!(offset(Disambiguation::Reject), None, "{name}");

        let value = PhpDatePattern::compile("Y-m-d H:i").unwrap().format(local);
        let now = PhpDateTime::from(local).in_zone(zone(name)).unwrap();
        let read = pattern.parse_at_with(&value, &now, Disambiguation::Later).unwrap();
        assert_eq!(read.offset_seconds(), second, "{name}");
        let rejected = pattern.parse_at_with(&value, &now, Disambiguation::Reject).unwrap_err();
        assert!(rejected.message.contains("repeated"), "{rejected}");
    }
}

#[test]
fn a_skipped_hour_can_move_either_way_or_be_an_error() {
    let skipped = date(2026, 3, 29).at(2, 30, 0, 0);
    let with = |disambiguation| PhpDateTime::new_with(skipped, zone("Europe/Madrid"), disambiguation);
    assert_eq!(with(Disambiguation::Compatible).unwrap().datetime(), &date(2026, 3, 29).at(3, 30, 0, 0));
    assert_eq!(with(Disambiguation::Later).unwrap().datetime(), &date(2026, 3, 29).at(3, 30, 0, 0));
    assert_eq!(with(Disambiguation::Earlier).unwrap().datetime(), &date(2026, 3, 29).at(1, 30, 0, 0));
    assert!(with(Disambiguation::Reject).unwrap_err().to_string().contains("skipped"));
}

#[test]
fn a_pattern_keeps_its_text_and_knows_if_it_can_read() {
    let pattern: PhpDatePattern = r"d/m/Y \a\t H:i".parse().unwrap();
    assert_eq!(pattern.as_str(), r"d/m/Y \a\t H:i");
    assert_eq!(pattern.to_string(), r"d/m/Y \a\t H:i");
    assert_eq!(format!("[{pattern:>8}]"), r"[d/m/Y \a\t H:i]");
    assert!(pattern.is_parseable());
    assert!("d\\".parse::<PhpDatePattern>().is_err());
    for letter in ["N", "w", "W", "o", "t", "L", "B", "I", "Z", "c", "r"] {
        let pattern = PhpDatePattern::compile_strict(&format!("Y {letter}")).unwrap();
        assert!(!pattern.is_parseable(), "{letter}");
    }
    assert!(PhpDatePattern::compile(r"\N Y").unwrap().is_parseable(), "an escaped letter is a literal");
}

#[test]
fn the_abbreviation_and_the_built_in_patterns_are_public() {
    let summer = PhpDateTime::new(date(2026, 7, 1).at(0, 0, 0, 0), zone("Europe/Madrid")).unwrap();
    assert_eq!(summer.abbreviation(), "CEST");
    assert_eq!(PhpDateTime::from(date(2026, 7, 1).at(0, 0, 0, 0)).abbreviation(), "UTC");
    let kinds = [Kind::Date, Kind::DateTime, Kind::Month];
    assert_eq!(kinds.map(Kind::default_pattern), ["d/m/Y", "d/m/Y h:i a", "m/Y"]);
    assert_eq!(kinds.map(Kind::cast_fallback), ["d/m/y", "d/m/y h:i A", "m/Y"]);
}

#[test]
fn unknown_settings_are_reported_though_deserializing_ignores_them() {
    let settings = json!({"datetime": "Y", "value": {"date_time": "Y", "date": "d"}, "filter": null});
    assert_eq!(DateConfig::unknown_keys(&settings), ["datetime", "value.date_time"]);
    let config: DateConfig = serde_json::from_value(json!({"datetime": "Y", "value": {"date_time": "Y"}})).unwrap();
    assert!(config.date_time.is_none() && config.value.date_time.is_none());
    let every_key = serde_json::to_value(DateConfig::default()).unwrap();
    assert!(DateConfig::unknown_keys(&every_key).is_empty());
    assert!(DateConfig::unknown_keys(&json!("d/m/Y")).is_empty());
}
