//! Any pattern and value: compile, parse every way, and format what was read. The input is `pattern NUL value`.
#![no_main]

use libfuzzer_sys::fuzz_target;
use php_dates::{PhpDatePattern, PhpDateTime, Zone, jiff::civil::date, jiff::tz::Disambiguation};

fuzz_target!(|input: &str| {
    let (pattern, value) = input.split_once('\0').unwrap_or((input, input));
    let Ok(pattern) = PhpDatePattern::compile(pattern) else { return };
    let _ = pattern.parse(value);
    for zone in ["UTC", "Europe/Madrid", "-03:30"] {
        let Some(zone) = Zone::parse(zone) else { return };
        let Ok(now) = PhpDateTime::new(date(2026, 3, 15).at(10, 20, 30, 123_456_000), zone) else { return };
        for disambiguation in [Disambiguation::Compatible, Disambiguation::Later, Disambiguation::Reject] {
            if let Ok(read) = pattern.parse_at_with(value, &now, disambiguation) {
                let _ = pattern.format(&read);
                let _ = read.timestamp();
                let _ = read.to_zoned_datetime();
                if let Some(madrid) = Zone::parse("Europe/Madrid") {
                    let _ = read.in_zone(madrid);
                }
            }
        }
    }
});
