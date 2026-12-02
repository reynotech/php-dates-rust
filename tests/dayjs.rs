//! Every pattern `to_dayjs` accepts must print in Day.js what it prints here. Needs Node and an installed Day.js:
//!
//! ```sh
//! DAYJS=/path/to/node_modules/dayjs cargo test --test dayjs -- --ignored
//! ```

use jiff::civil::date;
use php_dates::{PhpDatePattern, formats::to_dayjs};
use serde_json::json;
use std::{
    io::Write as _,
    process::{Command, Stdio},
};

/// The tokens `to_dayjs` translates, and two escaped letters.
const PIECES: [&str; 26] = [
    "Y", "y", "m", "n", "d", "j", "H", "G", "h", "g", "i", "s", "a", "A", "D", "l", "M", "F", "w", "v", "O", "P", "U",
    r"\h", r"\M", "-",
];

#[test]
#[ignore = "needs Node and Day.js"]
fn every_exported_pattern_formats_the_same_in_day_js() {
    assert!(std::env::var_os("DAYJS").is_some(), "set DAYJS to an installed node_modules/dayjs directory");
    let moments = [date(2026, 2, 3).at(4, 5, 6, 7_000_000), date(2031, 11, 22).at(23, 44, 55, 123_000_000)];
    let mut patterns = vec![];
    for first in PIECES {
        for second in PIECES {
            patterns.push(format!("{first}{second}"));
            for third in PIECES {
                patterns.push(format!("{first}{second}{third}"));
            }
        }
    }
    let mut cases = vec![];
    for pattern in &patterns {
        let Ok(format) = to_dayjs(pattern) else { continue };
        let php = PhpDatePattern::compile(pattern).unwrap();
        for moment in moments {
            cases.push(json!({
                "moment": moment.to_string(), "pattern": pattern, "format": format, "expected": php.format(moment),
            }));
        }
    }

    let mut node = Command::new("node")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/dayjs_check.cjs"))
        .env("TZ", "UTC")
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let input = serde_json::to_vec(&cases).unwrap();
    node.stdin.take().unwrap().write_all(&input).unwrap();
    assert!(node.wait().unwrap().success(), "see the output above");
}
