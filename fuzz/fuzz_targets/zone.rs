//! Any text as a zone, then a date at both ends of the calendar in it.
#![no_main]

use libfuzzer_sys::fuzz_target;
use php_dates::{PhpDatePattern, PhpDateTime, Zone, jiff::civil::DateTime};

fuzz_target!(|text: &str| {
    let Some(zone) = Zone::parse(text) else { return };
    let Ok(pattern) = PhpDatePattern::compile("c r e T P p U B I") else { return };
    for local in [DateTime::MIN, DateTime::MAX] {
        if let Ok(date) = PhpDateTime::new(local, zone.clone()) {
            let _ = pattern.format(&date);
        }
    }
});
