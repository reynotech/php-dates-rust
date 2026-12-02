//! Compiled patterns shared between threads: what is `Send + Sync`, and that every thread gets the answers one
//! thread gets alone.

use php_dates::{
    DateConfig, DatePatterns, Error, Kind, ParseError, PhpDatePattern, PhpDateTime, Purpose, Zone,
    formats::{self, to_dayjs},
    jiff::civil::{DateTime, date},
};
use std::sync::{Arc, Barrier};
use std::thread;

const fn send_sync<T: Send + Sync + 'static>() {}

// Checked by the compiler.
const _: () = {
    send_sync::<PhpDatePattern>();
    send_sync::<PhpDateTime>();
    send_sync::<Zone>();
    send_sync::<DateConfig>();
    send_sync::<DatePatterns>();
    send_sync::<Kind>();
    send_sync::<Purpose>();
    send_sync::<Error>();
    send_sync::<ParseError>();
};

const THREADS: usize = 8;
const ROUNDS: usize = 50;

const PATTERNS: &[&str] =
    &["d/m/Y", "d/m/y h:i A", "Y-m-d H:i:s.u", "!d M Y H:i e", "D, d F Y G:i:s P T", "U.u", "jS z \\W W N"];

const ZONES: &[&str] = &["UTC", "+05:30", "CEST", "Europe/Madrid", "America/Matamoros", "Australia/Lord_Howe"];

fn dates() -> [DateTime; 5] {
    [
        date(1965, 5, 1).at(0, 0, 0, 0),
        date(1969, 12, 31).at(23, 59, 59, 500_000_000),
        date(2026, 3, 29).at(2, 30, 0, 0),
        date(2026, 10, 25).at(2, 30, 15, 123_456_000),
        date(9999, 12, 31).at(23, 59, 59, 0),
    ]
}

/// Everything the patterns answer for every date and zone, as text.
fn answers(patterns: &[PhpDatePattern], first: usize) -> Vec<String> {
    let now = PhpDateTime::from(date(2026, 6, 15).at(12, 0, 0, 0));
    let mut answers = Vec::new();

    for index in 0..patterns.len() {
        // Each thread starts at a different pattern, so that different ones run at the same time.
        let index = (index + first) % patterns.len();
        let pattern = &patterns[index];

        for name in ZONES {
            // Looked up here, so that the time zone database is also reached from every thread.
            let zone = Zone::parse(name).unwrap();
            for local in dates() {
                let moment = PhpDateTime::new(local, zone.clone()).unwrap();
                let text = pattern.format(&moment);
                let mut written = String::new();
                pattern.format_into(&mut written, &moment).unwrap();
                assert_eq!(written, text);
                assert_eq!(pattern.formatted(&moment).to_string(), text);

                answers.push(format!(
                    "{index} {name} {local} | {text} | {:?} | {:?} | {:?}",
                    pattern.parse(&text),
                    pattern.parse_at(&text, &now),
                    pattern.parse_at("not a date", &now),
                ));
            }
        }
    }

    answers.sort();
    answers
}

#[test]
fn shared_patterns_answer_the_same_on_every_thread() {
    let patterns: Arc<[PhpDatePattern]> =
        PATTERNS.iter().map(|pattern| PhpDatePattern::compile(pattern).unwrap()).collect();
    let start = Barrier::new(THREADS);

    let from_threads: Vec<Vec<Vec<String>>> = thread::scope(|scope| {
        let workers: Vec<_> = (0..THREADS)
            .map(|worker| {
                let (patterns, start) = (Arc::clone(&patterns), &start);
                scope.spawn(move || {
                    start.wait();
                    (0..ROUNDS).map(|round| answers(&patterns, worker + round)).collect()
                })
            })
            .collect();
        workers.into_iter().map(|worker| worker.join().unwrap()).collect()
    });

    let alone = answers(&patterns, 0);
    assert_eq!(alone.len(), PATTERNS.len() * ZONES.len() * dates().len());
    for answered in from_threads.iter().flatten() {
        assert_eq!(answered, &alone);
    }
}

#[test]
fn one_configuration_is_resolved_and_exported_from_every_thread() {
    let config = DateConfig {
        value: DatePatterns { date: Some("d/m/Y".into()), ..DatePatterns::default() },
        ..DateConfig::default()
    };
    let resolve = || {
        let value = formats::format(&config, Kind::Date, Purpose::Value, None).unwrap();
        (to_dayjs(&value).unwrap(), formats::frontend_config(&config).unwrap())
    };
    let alone = resolve();
    let start = Barrier::new(THREADS);

    thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| {
                start.wait();
                for _ in 0..ROUNDS {
                    assert_eq!(resolve(), alone);
                }
            });
        }
    });
}

#[test]
fn the_display_adapter_can_cross_threads() {
    let pattern = PhpDatePattern::compile("d/m/Y").unwrap();
    let moment = PhpDateTime::from(date(2026, 2, 10).at(0, 0, 0, 0));
    let shown = pattern.formatted(&moment);

    let text = thread::scope(|scope| scope.spawn(move || shown.to_string()).join().unwrap());

    assert_eq!(text, "10/02/2026");
}
