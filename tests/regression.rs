//! One test per fixed finding. Every expected value was observed in PHP 8.5.0.

use jiff::{
    Timestamp,
    civil::{DateTime, date},
    tz::TimeZone,
};
use php_dates::{PhpDatePattern, PhpDateTime, Zone, formats::to_dayjs};

fn compile(pattern: &str) -> PhpDatePattern {
    PhpDatePattern::compile(pattern).unwrap()
}

fn utc_now() -> PhpDateTime {
    date(2026, 3, 15).at(10, 20, 30, 123_456_000).into()
}

fn zone(name: &str) -> Zone {
    Zone::parse(name).unwrap_or_else(|| panic!("zone {name}"))
}

/// `Y-m-d H:i:s.u|e|P` of `createFromFormat()` with `now` in `default`, or `None` when it fails.
fn read_in(pattern: &str, value: &str, default: &str) -> Option<String> {
    let now = utc_now().in_zone(zone(default)).unwrap();
    compile(pattern).parse_at(value, &now).ok().map(|date| compile("Y-m-d H:i:s.u|e|P").format(date))
}

/// The date `!` patterns give in UTC, or `None`.
fn read(pattern: &str, value: &str) -> Option<String> {
    let parsed = compile(pattern).parse_at(value, &utc_now()).ok()?;
    Some(compile("Y-m-d").format(parsed))
}

#[test]
fn pd01_timestamps_before_1970_round_down() {
    let show = |micros: i64| {
        let instant = Timestamp::from_microsecond(micros).unwrap();
        compile("U B").format(instant)
    };
    assert_eq!(show(-500_000), "-1 041");
    assert_eq!(show(-86_400_500_000), "-86401 041");
    assert_eq!(PhpDateTime::from(Timestamp::from_microsecond(-1).unwrap()).timestamp(), -1);

    let parsed = compile("!U.u").parse_at("-1.5", &utc_now()).unwrap();
    assert_eq!(compile("Y-m-d H:i:s.u U").format(parsed), "1969-12-31 23:59:59.500000 -1");
    assert!(compile("U.u").parse("-1.500000").is_some(), "the strict reader reads it back");
}

#[test]
fn pd03_the_end_of_the_calendar_works_in_every_kind_of_zone() {
    let cases = [
        ("UTC", 253_402_300_799_i64, "+00:00"),
        ("America/Matamoros", 253_402_322_399, "-06:00"),
        ("America/Mexico_City", 253_402_322_399, "-06:00"),
        ("Europe/Madrid", 253_402_297_199, "+01:00"),
        ("Australia/Sydney", 253_402_261_199, "+11:00"),
        ("+05:00", 253_402_282_799, "+05:00"),
        ("EST", 253_402_318_799, "-05:00"),
    ];
    for (name, timestamp, offset) in cases {
        let now = utc_now().in_zone(zone(name)).unwrap();
        let parsed = compile("!Y-m-d H:i:s")
            .parse_at("9999-12-31 23:59:59", &now)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(compile("Y-m-d H:i:s P U").format(&parsed), format!("9999-12-31 23:59:59 {offset} {timestamp}"));
        let first = compile("!Y-m-d").parse_at("-9999-01-01", &now);
        assert!(first.is_err(), "`Y` has no sign, in PHP either");
        assert!(PhpDateTime::new(date(-9999, 1, 1).at(0, 0, 0, 0), zone(name)).is_ok(), "{name}");
    }
    let end: DateTime = date(9999, 12, 31).at(23, 59, 59, 0);
    assert_eq!(PhpDateTime::from_utc(end, Zone::Utc).unwrap().datetime(), &end);
    assert!(compile("U").parse("253402300799").is_some(), "`U` reads what it prints");
}

#[test]
fn pd04_a_jiff_zone_without_a_name_keeps_its_offset() {
    let posix = TimeZone::posix("EST5EDT,M3.2.0,M11.1.0").unwrap();
    let instant: Timestamp = "2026-07-01T12:00:00Z".parse().unwrap();
    let date = PhpDateTime::from(instant.to_zoned_datetime(posix));
    assert_eq!(compile("H:i e P T I").format(&date), "08:00 -04:00 -04:00 EDT 1");
    assert_eq!(date.to_zoned_datetime().unwrap().timestamp(), instant);
    assert_eq!(date.to_zoned_datetime().unwrap().hour(), 8);
    let again = date.in_zone(date.zone().clone()).unwrap();
    assert_eq!(again.datetime(), date.datetime());
    assert_eq!(again.offset_seconds(), date.offset_seconds());
}

#[test]
fn pd05_star_takes_at_least_one_character() {
    assert_eq!(read("!d*z", "10340").as_deref(), Some("1970-02-10"));
    assert_eq!(read("!*d", "10"), None, "day 0");
    assert_eq!(read("!*d", "x10").as_deref(), Some("1970-01-10"));
    // A parenthesis does not stop it; a tab does.
    assert_eq!(read("!*d", "a)5").as_deref(), Some("1970-01-05"));
    assert_eq!(read("!*d", "ab\t5"), None);
}

#[test]
fn pd06_plus_consumes_nothing() {
    assert_eq!(read("!d+/m", "10/02").as_deref(), Some("1970-02-10"));
    assert_eq!(read("!d/+m/Y", "10/02/2026").as_deref(), Some("2026-02-10"));
    assert_eq!(read("!+d", "10").as_deref(), Some("1970-01-10"));
    assert_eq!(read("!+d", "10x"), None, "PHP warns about the data left");
}

#[test]
fn pd07_a_value_that_ends_early_only_allows_resets_and_plus() {
    for pattern in ["!d ", "!d*", "!d |", "!d !", "!d |+", "!d#", "!d?", r"!d\x"] {
        assert_eq!(read(pattern, "10"), None, "{pattern}");
    }
    for pattern in ["!d+", "!d|", "d!", "!d|+!"] {
        assert!(read(pattern, "10").is_some(), "{pattern}");
    }
}

#[test]
fn pd08_a_reset_keeps_an_offset_or_abbreviation_and_a_day_name() {
    let epoch = |zone: &str, offset: &str| Some(format!("1970-01-01 00:00:00.000000|{zone}|{offset}"));
    assert_eq!(read_in("!P!", "+05:00", "UTC"), epoch("+05:00", "+05:00"));
    assert_eq!(read_in("!e!", "EST", "America/Matamoros"), epoch("EST", "-05:00"));
    assert_eq!(read_in("!e!", "GMT", "America/Matamoros"), epoch("GMT", "+00:00"));
    assert_eq!(read_in("!P d !", "+05:00 10 ", "UTC"), epoch("+05:00", "+05:00"));
    // An identifier is dropped for the zone of `now`.
    for identifier in ["Europe/Madrid", "UTC", "Etc/UTC"] {
        assert_eq!(read_in("!e!", identifier, "America/Matamoros"), epoch("America/Matamoros", "-06:00"));
    }
    assert_eq!(read("D!", "Mon").as_deref(), Some("1970-01-05"));
}

#[test]
fn pd09_years_before_christ_print_as_php_does() {
    let show = |year: i16| compile("Y|y|c|r").format(date(year, 6, 15).at(10, 0, 0, 0));
    assert_eq!(show(-5), "-0005|-5|-005-06-15T10:00:00+00:00|Thu, 15 Jun -005 10:00:00 +0000");
    assert_eq!(show(-98), "-0098|-98|-098-06-15T10:00:00+00:00|Sun, 15 Jun -098 10:00:00 +0000");
    assert_eq!(show(-100), "-0100|00|-100-06-15T10:00:00+00:00|Fri, 15 Jun -100 10:00:00 +0000");
    assert_eq!(show(-1905), "-1905|-5|-1905-06-15T10:00:00+00:00|Wed, 15 Jun -1905 10:00:00 +0000");
    assert_eq!(show(5), "0005|05|0005-06-15T10:00:00+00:00|Wed, 15 Jun 0005 10:00:00 +0000");
}

#[test]
fn pd10_tokens_day_js_would_run_together_are_rejected() {
    // `nm` would be `MMM`, `mn` too, `wD` `dddd`, `jj` `DD` and `GH` `HH` followed by `H`.
    for pattern in ["nm", "mn", "mm", "wD", "Dw", "jj", "jd", "GH", "gh", "GG", "yY", "PO", "PP"] {
        assert!(to_dayjs(pattern).is_err(), "{pattern}: {:?}", to_dayjs(pattern));
    }
    for (pattern, expected) in [
        ("Ymd", "YYYYMMDD"),
        ("His", "HHmmss"),
        ("dj", "DDD"),
        ("HG", "HHH"),
        ("dd", "DDDD"),
        ("Yy", "YYYYYY"),
        ("n-m", "M-MM"),
        (r"n\hm", "M[h]MM"),
        ("YmdHisv", "YYYYMMDDHHmmssSSS"),
    ] {
        assert_eq!(to_dayjs(pattern).unwrap(), expected, "{pattern}");
    }
}

#[test]
fn a_value_that_sets_a_field_has_no_microseconds_of_its_own() {
    assert_eq!(read_in("d/m/Y", "10/02/2026", "UTC").unwrap(), "2026-02-10 10:20:30.000000|UTC|+00:00");
    assert_eq!(read_in("Y", "2026", "UTC").unwrap(), "2026-03-15 10:20:30.000000|UTC|+00:00");
    assert_eq!(read_in("D", "Sun", "UTC").unwrap(), "2026-03-15 10:20:30.123456|UTC|+00:00");
    assert_eq!(read_in("e", "UTC", "UTC").unwrap(), "2026-03-15 10:20:30.123456|UTC|+00:00");
}

#[test]
fn a_dotted_meridian_needs_both_dots() {
    let hour = |value: &str| compile("!g a").parse_at(value, &utc_now()).ok().map(|date| date.datetime().hour());
    for value in ["1 pm", "1 p.m.", "1 P.M.", "1 pM", "1 x pm"] {
        assert_eq!(hour(value), Some(13), "{value}");
    }
    for value in ["1 p.m", "1 P.M", "1 p", "1 pm.", "1 p.x."] {
        assert_eq!(hour(value), None, "{value}");
    }
}

#[test]
fn day_and_month_words_are_those_php_reads() {
    for word in ["Tues", "Thur", "Thurs", "Weds"] {
        assert_eq!(read("!D", word), None, "{word}");
    }
    assert_eq!(read("!D", "Mondays").as_deref(), Some("1970-01-05"));
    assert_eq!(read("!l", "tuesdays").as_deref(), Some("1970-01-06"));
    for (numeral, month) in [("v", "05"), ("X", "10"), ("xii", "12"), ("iV", "04")] {
        assert_eq!(read("!M", numeral), Some(format!("1970-{month}-01")), "{numeral}");
    }
    assert_eq!(read("!M", "xiii"), None);
}

#[test]
fn a_timestamp_may_carry_a_plus_sign() {
    assert_eq!(read("!U", "+86400").as_deref(), Some("1970-01-02"));
}

#[test]
fn zones_are_the_ones_php_takes() {
    for text in ["UTC+2", "gmt-03:30", "gmt+0530", "posixrules", "Posixrules", "localtime", "posix/Europe/Madrid"] {
        assert_eq!(Zone::parse(text), None, "{text}");
    }
    assert_eq!(Zone::parse("+02:"), Some(Zone::Offset(7200)));
    assert_eq!(Zone::parse("GMT+0530"), Some(Zone::Offset(19_800)));
    let epoch = "1970-01-01 00:00:00.000000|CET|+01:00";
    for value in ["(CET)", " CET", "((CET))", "\t(CET"] {
        assert_eq!(read_in("!e", value, "UTC").as_deref(), Some(epoch), "{value:?}");
    }
    assert_eq!(read_in("!e", "CET)", "UTC"), None);
}
