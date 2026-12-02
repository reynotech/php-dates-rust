use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use php_dates::{PhpDatePattern, PhpDateTime, Zone};

fn at(text: &str) -> DateTime {
    text.parse().unwrap()
}

fn parse(pattern: &str, value: &str) -> Option<String> {
    PhpDatePattern::compile(pattern).unwrap().parse(value).map(|date| date.strftime("%Y-%m-%d %H:%M:%S").to_string())
}

#[test]
fn the_strict_parse_reads_only_what_reads_back_identically() {
    assert_eq!(parse("d/m/Y", "10/02/2026").as_deref(), Some("2026-02-10 00:00:00"));
    assert_eq!(parse("d/m/Y", "31/02/2026"), None);
    assert_eq!(parse("m/Y", "02/2026").as_deref(), Some("2026-02-01 00:00:00"));
    assert_eq!(parse("m/Y", "2/2026"), None);
    assert_eq!(parse("d/m/y", "10/02/26").as_deref(), Some("2026-02-10 00:00:00"));
    assert_eq!(parse("d/m/Y", "10/02/2026 "), None);
    assert_eq!(parse("M Y", "Feb 2026").as_deref(), Some("2026-02-01 00:00:00"));
    assert_eq!(parse("M Y", "feb 2026"), None);
}

#[test]
fn the_strict_parse_reads_twelve_hour_times() {
    assert_eq!(parse("d/m/Y h:i a", "10/02/2026 12:05 am").as_deref(), Some("2026-02-10 00:05:00"));
    assert_eq!(parse("d/m/Y h:i A", "10/02/2026 01:30 PM").as_deref(), Some("2026-02-10 13:30:00"));
    assert_eq!(parse("d/m/Y h:i a", "10/02/2026 13:00 pm"), None);
    assert_eq!(parse("h:i", "01:30"), None, "a 12-hour time needs am or pm");
}

#[test]
fn the_pattern_formats_and_parses_in_english() {
    let pattern = PhpDatePattern::compile(r"l \t\h\e jS \of F Y, g:ia").unwrap();
    let moment = at("2026-02-03T16:05:00");
    assert_eq!(pattern.format(moment), "Tuesday the 3rd of February 2026, 4:05pm");
    assert_eq!(pattern.parse("Tuesday the 3rd of February 2026, 4:05pm"), Some(moment));
}

#[test]
fn a_pattern_can_be_checked_before_it_is_used() {
    assert!(PhpDatePattern::compile("Y-m-d q").is_ok(), "PHP prints an unknown letter");
    assert!(PhpDatePattern::compile_strict("Y-m-d q").is_err());
    assert!(PhpDatePattern::compile_strict(r"Y-m-d \q").is_ok());
    assert!(PhpDatePattern::compile("Y-m-d\\").is_err(), "a pattern cannot end with an escape");
}

#[test]
fn formatting_reads_the_zone() {
    let date = PhpDateTime::new(at("2026-07-01T08:30:00"), Zone::parse("Europe/Madrid").unwrap()).unwrap();
    let show = |pattern: &str| PhpDatePattern::compile(pattern).unwrap().format(&date);
    assert_eq!(show("c"), "2026-07-01T08:30:00+02:00");
    assert_eq!(show("e T I O P p Z"), "Europe/Madrid CEST 1 +0200 +02:00 +02:00 7200");
    assert_eq!(show("U"), "1782887400");
    assert_eq!(show("r"), "Wed, 01 Jul 2026 08:30:00 +0200");
}

#[test]
fn a_zoned_value_formats_in_its_own_zone() {
    let instant: Timestamp = "2026-02-10T12:00:00Z".parse().unwrap();
    let zoned = instant.to_zoned_datetime(TimeZone::get("Asia/Tokyo").unwrap());
    assert_eq!(PhpDatePattern::compile("Y-m-d H:i T").unwrap().format(zoned), "2026-02-10 21:00 JST");
    assert_eq!(PhpDatePattern::compile("Y-m-d H:i T").unwrap().format(instant), "2026-02-10 12:00 UTC");
}

#[test]
fn a_skipped_hour_moves_forward_and_a_repeated_hour_is_the_first() {
    let madrid = Zone::parse("Europe/Madrid").unwrap();
    let skipped = PhpDateTime::new(at("2026-03-29T02:30:00"), madrid.clone()).unwrap();
    assert_eq!(skipped.datetime().to_string(), "2026-03-29T03:30:00");
    let repeated = PhpDateTime::new(at("2026-10-25T02:30:00"), madrid).unwrap();
    assert_eq!(repeated.offset_seconds(), 7200);
}

#[test]
fn zones_read_identifiers_abbreviations_and_offsets() {
    assert_eq!(Zone::parse("utc"), Some(Zone::Utc));
    assert!(matches!(Zone::parse("europe/madrid"), Some(Zone::Named(_))));
    assert!(matches!(Zone::parse("cest"), Some(Zone::Abbreviation { offset: 7200, dst: true, .. })));
    for (text, seconds) in [("+02:00", 7200), ("+0200", 7200), ("+02", 7200), ("-0330", -12_600), ("GMT+2", 7200)] {
        assert_eq!(Zone::parse(text), Some(Zone::Offset(seconds)), "{text}");
    }
    assert_eq!(Zone::parse("Nowhere/City"), None);
    assert_eq!(Zone::parse("+25:60"), None);
}

#[test]
fn parse_fills_what_the_value_leaves_out_from_now() {
    let now = PhpDateTime::new(at("2026-03-15T10:20:30.123456"), Zone::Utc).unwrap();
    let shown = |pattern: &str, value: &str| {
        PhpDatePattern::compile(pattern)
            .unwrap()
            .parse_at(value, &now)
            .map(|date| PhpDatePattern::compile("Y-m-d H:i:s.u").unwrap().format(date))
    };
    // PHP copies the time of `now` but not its microseconds when the value sets a date field.
    assert_eq!(shown("d/m", "05/06").unwrap(), "2026-06-05 10:20:30.000000");
    assert_eq!(shown("D", "Sun").unwrap(), "2026-03-15 10:20:30.123456", "a day name sets no field");
    assert_eq!(shown("H:i", "07:05").unwrap(), "2026-03-15 07:05:00.000000", "a time zeroes the rest of the time");
    assert_eq!(shown("!d/m/Y", "05/06/2024").unwrap(), "2024-06-05 00:00:00.000000");
    assert_eq!(shown("d/m/Y|", "05/06/2024").unwrap(), "2024-06-05 00:00:00.000000");
}

#[test]
fn parse_reports_what_went_wrong() {
    let now = PhpDateTime::new(at("2026-03-15T10:20:30"), Zone::Utc).unwrap();
    let error = |pattern: &str, value: &str| {
        PhpDatePattern::compile(pattern).unwrap().parse_at(value, &now).unwrap_err().message
    };
    assert_eq!(error("d/m/Y", "31/02/2026"), "The parsed date was invalid");
    assert_eq!(error("H:i", "25:00"), "The parsed time was invalid");
    assert_eq!(error("d/m/Y", "10/02/2026 x"), "Trailing data");
    assert_eq!(error("d/m/Y H:i", "10/02/2026"), "Not enough data available to satisfy format");
    assert_eq!(error("d-m", "10/02"), "The format separator does not match");
    assert_eq!(error("N", "3"), "The format character is not supported by createFromFormat()");
    assert_eq!(error("a", "pm"), "Meridian can only come after an hour has been found");
    assert_eq!(error("z Y", "40 2026"), "A 'day of year' can only come after a year has been found");
}

#[test]
fn a_zone_in_the_value_labels_the_fields_taken_from_now() {
    let now = PhpDateTime::new(at("2026-03-15T10:20:30"), Zone::Utc).unwrap();
    let parsed = PhpDatePattern::compile("d/m/Y O").unwrap().parse_at("05/06/2024 +0530", &now).unwrap();
    assert_eq!(parsed.datetime().to_string(), "2024-06-05T10:20:30");
    assert_eq!(parsed.offset_seconds(), 19_800);
    assert_eq!(parsed.timestamp(), 1_717_563_030);
}

#[test]
fn a_parsed_value_moves_to_other_zones() {
    let now = PhpDateTime::new(at("2026-03-15T10:20:30"), Zone::Utc).unwrap();
    let parsed = PhpDatePattern::compile("Y-m-d H:i:s e").unwrap().parse_at("2026-02-10 12:00:00 UTC", &now).unwrap();
    let tokyo = parsed.in_zone(Zone::parse("Asia/Tokyo").unwrap()).unwrap();
    assert_eq!(tokyo.datetime().to_string(), "2026-02-10T21:00:00");
    assert_eq!(parsed.timestamp(), tokyo.timestamp());
    assert_eq!(tokyo.to_zoned_datetime().unwrap().to_string(), "2026-02-10T21:00:00+09:00[Asia/Tokyo]");
}

#[test]
fn parse_now_reads_the_clock() {
    let parsed = PhpDatePattern::compile("H:i").unwrap().parse_now("07:05", &Zone::Utc).unwrap();
    assert_eq!(parsed.datetime().hour(), 7);
    assert_eq!(parsed.datetime().year(), TimeZone::UTC.to_datetime(Timestamp::now()).year());
}
