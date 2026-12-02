//! Properties that hold for any input. `PROPTEST_CASES` raises the number of cases.

use jiff::{
    Timestamp,
    civil::{self, Date, DateTime},
    tz::{Disambiguation, TimeZone},
};
use php_dates::{PhpDatePattern, PhpDateTime, Zone, formats::to_dayjs};
use proptest::prelude::*;

/// Every character with a meaning in a pattern, and a few without.
const PATTERN: &str = r"[dDjlNSwzWFmMntLoXxYyaABgGhHisuveIOPpTZcrU\\ #?*!|+;:/.,()qQé-]{0,10}";

fn civil_datetime(years: std::ops::RangeInclusive<i16>) -> impl Strategy<Value = DateTime> {
    (years, 1i8..=12, 1i8..=31, 0i8..24, 0i8..60, 0i8..60, 0i32..1_000_000).prop_map(
        |(year, month, day, hour, minute, second, micro)| {
            let first = civil::date(year, month, 1);
            let date = Date::new(year, month, day.min(first.days_in_month())).unwrap();
            date.at(hour, minute, second, micro * 1000)
        },
    )
}

fn any_datetime() -> impl Strategy<Value = DateTime> {
    prop_oneof![
        8 => civil_datetime(-9999..=9999),
        4 => civil_datetime(1969..=2040),
        1 => Just(DateTime::MIN),
        1 => Just(DateTime::MAX),
    ]
}

fn any_zone() -> impl Strategy<Value = Zone> {
    let named = [
        "UTC",
        "Europe/Madrid",
        "America/Matamoros",
        "Australia/Lord_Howe",
        "Pacific/Apia",
        "America/Havana",
        "Asia/Kolkata",
        "EST",
        "CEST",
        "Z",
    ];
    let posix = Zone::from(TimeZone::posix("EST5EDT,M3.2.0,M11.1.0").unwrap());
    prop_oneof![
        proptest::sample::select(named.to_vec()).prop_map(|name| Zone::parse(name).unwrap()),
        (-93_599i32..=93_599).prop_map(Zone::Offset),
        Just(posix),
    ]
}

fn compile(pattern: &str) -> PhpDatePattern {
    PhpDatePattern::compile(pattern).unwrap()
}

/// Patterns whose values can only be read one way: every date and time field once, in any order, each followed by a
/// separator that ends a day name and that no number or word runs into, and at most a numeric or identifier zone, last.
/// `T` is left out: not every abbreviation it prints is one the crate reads.
fn unambiguous_pattern() -> impl Strategy<Value = (String, &'static str)> {
    use proptest::sample::select;
    let separators = [" ", "-", "/", ".", ":", ",", ";", " (", ") ", r" \a\t ", r" \T "];
    let fields = (
        select(vec!["Y"]),
        select(vec!["m", "n", "M", "F"]),
        select(vec!["d", "j", "jS", "dS"]),
        select(vec!["", "D", "l"]),
        select(vec!["H", "G", "h a", "g A"]),
        select(vec!["i"]),
        select(vec!["s", "s.u", "s.v"]),
    )
        .prop_map(|(year, month, day, name, hour, minute, second)| vec![year, month, day, name, hour, minute, second])
        .prop_shuffle();
    (fields, proptest::collection::vec(select(separators.to_vec()), 7), select(vec!["", "P", "O", "p", "e"])).prop_map(
        |(fields, separators, zone)| {
            let mut pattern = String::new();
            for (field, separator) in fields.iter().zip(separators).filter(|(field, _)| !field.is_empty()) {
                pattern.push_str(field);
                pattern.push_str(separator);
            }
            pattern.push_str(zone);
            (pattern, zone)
        },
    )
}

/// The tokens Day.js takes from a format, the way its own regular expression does: the longest of each run.
fn dayjs_tokens(format: &str) -> Vec<String> {
    let mut tokens = vec![];
    let mut rest = format;
    while let Some(first) = rest.chars().next() {
        let length = if first == '[' {
            rest.find(']').map_or(rest.len(), |end| end + 1)
        } else {
            let longest = match first {
                'Y' | 'M' | 'd' => 4,
                'S' => 3,
                'D' | 'H' | 'h' | 'm' | 's' | 'Z' => 2,
                _ => first.len_utf8(),
            };
            rest.chars().take(longest).take_while(|c| *c == first).count() * first.len_utf8()
        };
        tokens.push(rest[..length].to_owned());
        rest = &rest[length..];
    }
    tokens
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn writing_into_a_buffer_gives_what_format_gives(pattern in PATTERN, local in any_datetime(), zone in any_zone()) {
        let (Ok(pattern), Ok(date)) = (PhpDatePattern::compile(&pattern), PhpDateTime::new(local, zone)) else {
            return Ok(());
        };
        let formatted = pattern.format(&date);
        let mut buffer = String::from("kept ");
        pattern.format_into(&mut buffer, &date).unwrap();
        prop_assert_eq!(&buffer, &format!("kept {formatted}"));
        prop_assert_eq!(pattern.formatted(&date).to_string(), formatted);
    }

    #[test]
    fn no_pattern_and_value_panic(
        pattern in PATTERN,
        value in prop_oneof![r"[0-9a-zA-Z :+./()#_,;é\t\u{a0}-]{0,40}", any::<String>(), r"[0-9+-]{0,40}"],
        local in any_datetime(),
        zone in any_zone(),
    ) {
        let _ = Zone::parse(&value);
        let _ = to_dayjs(&value);
        let Ok(pattern) = PhpDatePattern::compile(&pattern) else { return Ok(()) };
        let _ = pattern.parse(&value);
        let Ok(now) = PhpDateTime::new(local, zone) else { return Ok(()) };
        for disambiguation in [Disambiguation::Compatible, Disambiguation::Later, Disambiguation::Reject] {
            if let Ok(date) = pattern.parse_at_with(&value, &now, disambiguation) {
                let _ = compile("c r e T P p U u B").format(&date);
                let _ = date.to_zoned_datetime();
            }
        }
    }

    #[test]
    fn what_an_unambiguous_pattern_formats_parses_back(
        (source, zone_token) in unambiguous_pattern(),
        local in civil_datetime(0..=9999),
        now in civil_datetime(0..=9999),
        zone in any_zone(),
    ) {
        let Ok(date) = PhpDateTime::new(local, zone) else { return Ok(()) };
        let pattern = compile(&source);
        let value = pattern.format(&date);
        let parsed = pattern.parse_at(&value, &PhpDateTime::from(now));
        prop_assert!(parsed.is_ok(), "{source:?} wrote {value:?}: {parsed:?}");
        let parsed = parsed.unwrap();

        // The pattern prints microseconds, milliseconds or neither.
        let nanos = date.datetime().subsec_nanosecond();
        let kept = if source.contains(".u") {
            nanos
        } else if source.contains(".v") {
            nanos / 1_000_000 * 1_000_000
        } else {
            0
        };
        let expected = date.datetime().with().subsec_nanosecond(kept).build().unwrap();
        prop_assert_eq!(parsed.datetime(), &expected, "{:?} wrote {:?}", source, value);

        let offset = date.offset_seconds();
        match zone_token {
            // No zone in the value: the one of `now`.
            "" => prop_assert_eq!(parsed.zone(), &Zone::Utc),
            // An identifier keeps even the seconds of a local mean time.
            "e" if matches!(date.zone(), Zone::Named(tz) if tz.iana_name().is_some()) => {
                prop_assert_eq!(parsed.offset_seconds(), offset, "{:?} wrote {:?}", source, value);
            }
            // A written offset has hours and minutes only.
            _ => prop_assert_eq!(parsed.offset_seconds(), offset / 60 * 60, "{:?} wrote {:?}", source, value),
        }

        // The strict reader agrees when there is no zone for it to drop.
        if zone_token.is_empty() {
            prop_assert_eq!(pattern.parse(&value), Some(expected), "{:?} wrote {:?}", source, value);
        }
    }

    #[test]
    fn a_compiled_pattern_keeps_its_text_and_format_only_tokens_do_not_parse(
        pattern in PATTERN,
        local in any_datetime(),
        zone in any_zone(),
    ) {
        let (Ok(pattern), Ok(date)) = (PhpDatePattern::compile(&pattern), PhpDateTime::new(local, zone)) else {
            return Ok(());
        };
        prop_assert_eq!(PhpDatePattern::compile(pattern.as_str()).unwrap(), pattern.clone());
        let value = pattern.format(&date);
        let _ = pattern.parse(&value);
        let parsed = pattern.parse_at(&value, &date);
        if !pattern.is_parseable() {
            prop_assert!(parsed.is_err());
        }
    }

    #[test]
    fn the_strict_parse_reads_back_what_it_formats(local in civil_datetime(0..=9999)) {
        let pattern = compile("Y-m-d H:i:s.u");
        prop_assert_eq!(pattern.parse(&pattern.format(local)), Some(local));
        let names = compile("l, F j, Y g:i:s.u a");
        prop_assert_eq!(names.parse(&names.format(local)), Some(local));
    }

    #[test]
    fn two_digit_years_read_back_from_1970_to_2069(local in civil_datetime(1970..=2069)) {
        let pattern = compile("d/m/y H:i:s.u");
        prop_assert_eq!(pattern.parse(&pattern.format(local)), Some(local));
    }

    #[test]
    fn a_unix_time_reads_back(local in civil_datetime(-9999..=9999)) {
        let pattern = compile("U.u");
        let parsed = compile("!U.u").parse_at(&pattern.format(local), &PhpDateTime::from(local)).unwrap();
        prop_assert_eq!(parsed.datetime(), &local);
        prop_assert_eq!(parsed.timestamp(), PhpDateTime::from(local).timestamp());
    }

    #[test]
    fn the_timestamp_is_the_instant_rounded_down(micros in -377_705_000_000_000_000i64..253_402_000_000_000_000) {
        let instant = Timestamp::from_microsecond(micros).unwrap();
        let date = PhpDateTime::from(instant);
        prop_assert_eq!(date.timestamp(), micros.div_euclid(1_000_000));
        prop_assert_eq!(date.to_timestamp().unwrap(), instant);
    }

    #[test]
    fn changing_zone_keeps_the_instant(
        micros in -62_000_000_000_000_000i64..253_000_000_000_000_000,
        from in any_zone(),
        to in any_zone(),
    ) {
        let instant = Timestamp::from_microsecond(micros).unwrap();
        let date = PhpDateTime::from_timestamp(instant, from).unwrap();
        prop_assert_eq!(date.to_timestamp().unwrap(), instant);
        prop_assert_eq!(date.timestamp(), micros.div_euclid(1_000_000));
        let moved = date.in_zone(to).unwrap();
        prop_assert_eq!(moved.to_timestamp().unwrap(), instant);
        prop_assert_eq!(moved.timestamp(), date.timestamp());
    }

    #[test]
    fn every_wall_clock_time_works_in_every_zone(local in any_datetime(), zone in any_zone()) {
        // The only exception: a skipped hour at the very end of the calendar would move past it.
        let Ok(date) = PhpDateTime::new(local, zone.clone()) else {
            prop_assert!(local.year() == 9999 && local.month() == 12);
            return Ok(());
        };
        // `U` is exact, never clamped to the range of jiff's `Timestamp`.
        let wall = PhpDateTime::from(*date.datetime()).timestamp();
        prop_assert_eq!(date.timestamp(), wall - i64::from(date.offset_seconds()));
    }

    #[test]
    fn week_and_leap_year_tokens_are_the_iso_ones(local in civil_datetime(-9999..=9999)) {
        let week = local.date().iso_week_date();
        let leap = u8::from(local.date().in_leap_year());
        let expected = format!(
            "{}|{:02}|{}|{leap}",
            week.year(),
            week.week(),
            week.weekday().to_monday_one_offset()
        );
        prop_assert_eq!(compile("o|W|N|L").format(local), expected);
    }

    #[test]
    fn exported_patterns_keep_their_tokens_apart(pieces in proptest::collection::vec(
        proptest::sample::select(vec![
            "Y", "y", "m", "n", "d", "j", "H", "G", "h", "g", "i", "s", "a", "A", "D", "l", "M", "F", "w", "v", "O",
            "P", "U", "-", " ", r"\x",
        ]),
        1..8,
    )) {
        let Ok(exported) = to_dayjs(&pieces.concat()) else { return Ok(()) };
        // Exporting each piece alone says which tokens the whole must be read as.
        let expected: Vec<String> = pieces
            .iter()
            .map(|piece| if piece.trim().is_empty() { (*piece).to_owned() } else { to_dayjs(piece).unwrap() })
            .collect();
        prop_assert_eq!(dayjs_tokens(&exported), expected);
    }
}

#[test]
fn leap_years_of_the_gregorian_calendar() {
    let leap = |year| compile("L").format(civil::date(year, 6, 1).at(0, 0, 0, 0));
    assert_eq!([leap(1900), leap(2000), leap(2100), leap(2400)], ["0", "1", "0", "1"]);
}
