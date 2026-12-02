//! Compile, format and parse costs: `cargo bench --bench patterns`.

use criterion::{Criterion, criterion_group, criterion_main};
use jiff::civil::{DateTime, date};
use php_dates::{PhpDatePattern, PhpDateTime, Zone};
use std::hint::black_box;

fn patterns(c: &mut Criterion) {
    let moment: DateTime = date(2026, 2, 10).at(13, 5, 9, 123_456_000);
    let pattern = PhpDatePattern::compile("Y-m-d H:i:s").unwrap();
    let offsets = PhpDatePattern::compile("c e T P O").unwrap();
    let zoned = PhpDateTime::new(moment, Zone::parse("Europe/Madrid").unwrap()).unwrap();
    let now = PhpDateTime::from(moment);

    c.bench_function("compile", |b| b.iter(|| PhpDatePattern::compile(black_box("Y-m-d H:i:s"))));
    c.bench_function("datetime_from_civil", |b| b.iter(|| PhpDateTime::from(black_box(moment))));
    c.bench_function("datetime_in_named_zone", |b| {
        let zone = Zone::parse("Europe/Madrid").unwrap();
        b.iter(|| PhpDateTime::new(black_box(moment), zone.clone()));
    });
    c.bench_function("format_civil", |b| b.iter(|| pattern.format(black_box(moment))));
    c.bench_function("format_zoned_offsets", |b| b.iter(|| offsets.format(black_box(&zoned))));
    c.bench_function("format_into_civil", |b| {
        let mut out = String::with_capacity(64);
        b.iter(|| {
            out.clear();
            pattern.format_into(&mut out, black_box(&now))
        });
    });
    c.bench_function("format_into_zoned_offsets", |b| {
        let mut out = String::with_capacity(128);
        b.iter(|| {
            out.clear();
            offsets.format_into(&mut out, black_box(&zoned))
        });
    });
    c.bench_function("parse_strict_ok", |b| b.iter(|| pattern.parse(black_box("2026-02-10 13:05:09"))));
    c.bench_function("parse_strict_error", |b| b.iter(|| pattern.parse(black_box("10/02/2026"))));
    c.bench_function("parse_at", |b| b.iter(|| pattern.parse_at(black_box("2026-02-10 13:05:09"), &now)));
}

criterion_group!(benches, patterns);
criterion_main!(benches);
