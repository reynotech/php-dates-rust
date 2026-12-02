//! Any text as a pattern to export or compile.
#![no_main]

use libfuzzer_sys::fuzz_target;
use php_dates::{PhpDatePattern, formats::to_dayjs};

fuzz_target!(|text: &str| {
    let _ = to_dayjs(text);
    let _ = PhpDatePattern::compile_strict(text);
});
