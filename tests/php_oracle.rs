//! Every expectation here is what PHP itself answers (`tests/fixtures/generate.php` and `generate_edges.php`).
//!
//! To compare with the PHP of this machine, or with other random cases, generate the fixtures elsewhere and point
//! `PHP_ORACLE` / `PHP_ORACLE_EDGES` at them (see `tests/differential.sh`).

use jiff::{civil::DateTime, tz::Disambiguation};
use php_dates::{PhpDatePattern, PhpDateTime, Zone};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Deserialize)]
struct Fixture {
    format: Vec<FormatCase>,
    parse: Vec<ParseCase>,
}

#[derive(Deserialize)]
struct FormatCase {
    moment: String,
    zone: String,
    pattern: String,
    expected: String,
}

#[derive(Deserialize)]
struct ParseCase {
    pattern: String,
    value: String,
    now: String,
    zone: String,
    expected: Option<String>,
    micro: bool,
}

#[derive(Deserialize)]
struct Edges {
    format: Vec<FormatCase>,
    parse: Vec<ParseCase>,
    strict: Vec<StrictCase>,
    zones: Vec<ZoneCase>,
    transitions: Vec<Transition>,
}

#[derive(Deserialize)]
struct Transition {
    zone: String,
    ts: i64,
    offset: i32,
}

/// Zones whose daylight saving changes differ between PHP's time zone data and this system's: nothing to compare.
fn other_zone_data(edges: &Edges) -> BTreeSet<&str> {
    let differs = |change: &&Transition| {
        let zone = jiff::tz::db().get(&change.zone).unwrap();
        let at = jiff::Timestamp::from_second(change.ts).unwrap();
        zone.to_offset(at).seconds() != change.offset
    };
    edges.transitions.iter().filter(differs).map(|change| change.zone.as_str()).collect()
}

#[derive(Deserialize)]
struct StrictCase {
    pattern: String,
    value: String,
    expected: Option<String>,
}

#[derive(Deserialize)]
struct ZoneCase {
    text: String,
    expected: Option<String>,
    offset: Option<i32>,
}

fn load(variable: &str, default: &str) -> String {
    std::env::var(variable).map_or_else(
        |_| default.to_owned(),
        |path| std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}")),
    )
}

fn fixture() -> Fixture {
    serde_json::from_str(&load("PHP_ORACLE", include_str!("fixtures/php_oracle.json"))).unwrap()
}

fn edges() -> Edges {
    serde_json::from_str(&load("PHP_ORACLE_EDGES", include_str!("fixtures/php_oracle_edges.json"))).unwrap()
}

fn naive(text: &str) -> DateTime {
    DateTime::strptime("%Y-%m-%d %H:%M:%S%.f", text)
        .or_else(|_| DateTime::strptime("%Y-%m-%d %H:%M:%S", text))
        .unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn report(kind: &str, total: usize, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{} of {total} {kind} cases differ from PHP:\n{}",
        failures.len(),
        failures.iter().take(60).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn format_matches_php_for_every_token() {
    let fixture = fixture();
    let mut failures = vec![];
    for case in &fixture.format {
        let zone = Zone::parse(&case.zone).unwrap_or_else(|| panic!("zone {}", case.zone));
        let date = PhpDateTime::new(naive(&case.moment), zone).unwrap();
        let actual = PhpDatePattern::compile(&case.pattern).unwrap().format(date);
        if actual != case.expected {
            failures.push(format!(
                "format {:?} of {} in {}: PHP {:?}, here {actual:?}",
                case.pattern, case.moment, case.zone, case.expected
            ));
        }
    }
    report("format", fixture.format.len(), &failures);
}

/// The cases `createFromFormat()` answers differently. One difference is accepted: a repeated wall-clock time, where
/// PHP sometimes takes the second one (see the README) and this crate the first unless told otherwise;
/// [`Disambiguation::Later`] must then give PHP's answer.
fn differences<'a>(cases: impl Iterator<Item = &'a ParseCase>, shown_as: &str) -> Vec<String> {
    let mut failures = vec![];
    let mut repeated = 0;
    for case in cases {
        let now = PhpDateTime::new(naive(&case.now), Zone::parse(&case.zone).unwrap()).unwrap();
        let pattern = PhpDatePattern::compile(&case.pattern).unwrap();
        let micro = if case.micro { ".u" } else { "" };
        let shown = PhpDatePattern::compile(&shown_as.replace("{micro}", micro)).unwrap();
        let read = |disambiguation| {
            pattern.parse_at_with(&case.value, &now, disambiguation).ok().map(|date| shown.format(date))
        };
        let actual = read(Disambiguation::Compatible);
        if actual == case.expected {
            continue;
        }
        if read(Disambiguation::Reject).is_none() && read(Disambiguation::Later) == case.expected {
            repeated += 1;
            continue;
        }
        failures.push(format!(
            "parse {:?} with {:?} (now {} in {}): PHP {:?}, here {actual:?}",
            case.pattern, case.value, case.now, case.zone, case.expected
        ));
    }
    println!("{repeated} repeated wall-clock times where PHP takes the second");
    failures
}

#[test]
fn parse_matches_php_create_from_format() {
    let fixture = fixture();
    let failures = differences(fixture.parse.iter(), "Y-m-d H:i:s{micro}|e|P");
    report("parse", fixture.parse.len(), &failures);
}

#[test]
fn edge_formatting_matches_php() {
    let edges = edges();
    let mut failures = vec![];
    for case in &edges.format {
        let date = PhpDateTime::new(naive(&case.moment), Zone::parse(&case.zone).unwrap()).unwrap();
        let actual = PhpDatePattern::compile(&case.pattern).unwrap().format(date);
        if actual != case.expected {
            failures.push(format!("{} in {}: PHP {:?}, here {actual:?}", case.moment, case.zone, case.expected));
        }
    }
    report("edge format", edges.format.len(), &failures);
}

#[test]
fn edge_parsing_matches_php_create_from_format() {
    let edges = edges();
    let skipped = other_zone_data(&edges);
    println!("zones skipped for other time zone data: {skipped:?}");
    let comparable =
        edges.parse.iter().filter(|case| !skipped.iter().any(|zone| case.zone == *zone || case.value.ends_with(zone)));
    let failures = differences(comparable, "Y-m-d H:i:s{micro}|e|P|U");
    report("edge parse", edges.parse.len(), &failures);
}

#[test]
fn the_strict_parse_matches_php() {
    let edges = edges();
    let mut failures = vec![];
    for case in &edges.strict {
        let actual = PhpDatePattern::compile(&case.pattern)
            .unwrap()
            .parse(&case.value)
            .map(|date| date.strftime("%Y-%m-%d %H:%M:%S%.6f").to_string());
        if actual != case.expected {
            failures
                .push(format!("{:?} with {:?}: PHP {:?}, here {actual:?}", case.pattern, case.value, case.expected));
        }
    }
    report("strict parse", edges.strict.len(), &failures);
}

/// Accepted: an identifier PHP knows that the time zone database of this system does not have.
#[test]
fn zones_match_new_date_time_zone() {
    let edges = edges();
    // `tests/differential.sh` asks the PHP of the machine, and for these names PHP does not agree with itself: 8.5.13
    // keeps the seconds of an offset where 8.5.0 drops them, and a build that reads the system's zoneinfo takes
    // `posixrules` and `localtime`. The committed fixture (PHP 8.5.0) still checks them.
    let fresh = std::env::var_os("PHP_ORACLE_EDGES").is_some();
    let varies_between_builds = ["+053015", "+05:30:15", "posixrules", "localtime"];
    let mut failures = vec![];
    for case in &edges.zones {
        if fresh && varies_between_builds.iter().any(|name| case.text.eq_ignore_ascii_case(name)) {
            continue;
        }
        let actual = Zone::parse(&case.text).map(|zone| {
            let date = PhpDateTime::new(naive("2026-07-01 00:00:00"), zone).unwrap();
            let offset = (!matches!(date.zone(), Zone::Named(_) | Zone::Utc)).then(|| date.offset_seconds());
            (PhpDatePattern::compile("e").unwrap().format(&date), offset)
        });
        let ok = match (&case.expected, &actual) {
            (None, None) => true,
            (Some(name), Some((here, offset))) => {
                // PHP keeps `UTC` and `GMT` apart from identifiers; compare names without case.
                name.eq_ignore_ascii_case(here) && (case.offset.is_none() || offset.is_none() || *offset == case.offset)
            }
            (Some(name), None) => name.contains('/') && jiff::tz::db().get(name).is_err(),
            (None, Some(_)) => false,
        };
        if !ok {
            failures.push(format!("{:?}: PHP {:?} {:?}, here {actual:?}", case.text, case.expected, case.offset));
        }
    }
    report("zone", edges.zones.len(), &failures);
}
