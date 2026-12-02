//! `date()` / `DateTime::format()`.

use crate::{
    PhpDatePattern, PhpDateTime, Zone,
    names::{DAYS, MONTHS, ordinal_suffix},
    pattern::Token,
    zone::compact_offset,
};
use std::fmt::Write as _;

impl PhpDatePattern {
    /// Format like `DateTime::format()`. A jiff `civil::DateTime` is read as UTC; pass a [`PhpDateTime`], a `ZonedDateTime` or a
    /// `Timestamp` to format in another zone.
    #[must_use]
    pub fn format(&self, date: impl Into<PhpDateTime>) -> String {
        let date = date.into();
        let mut out = String::new();
        for token in &self.tokens {
            write_token(&mut out, *token, &date);
        }
        out
    }
}

fn write_token(out: &mut String, token: Token, date: &PhpDateTime) {
    let local = date.datetime();
    let day = local.date();
    let hour = i32::from(local.hour());
    let hour12 = if hour % 12 == 0 { 12 } else { hour % 12 };
    let year = i32::from(local.year());
    let micros = local.subsec_nanosecond() / 1000;
    let offset = date.offset_seconds();
    let weekday = i32::from(day.weekday().to_monday_zero_offset());
    let name_of_day = DAYS[usize::try_from(weekday).unwrap_or(0)];
    let name_of_month = MONTHS[usize::try_from(local.month() - 1).unwrap_or(0)];
    let _ = match token {
        Token::Literal(c) | Token::Escaped(c) => {
            out.push(c);
            Ok(())
        }
        Token::Day2 => write!(out, "{:02}", local.day()),
        Token::DayShort => write!(out, "{}", &name_of_day[..3]),
        Token::Day => write!(out, "{}", local.day()),
        Token::DayName => write!(out, "{name_of_day}"),
        Token::IsoWeekday => write!(out, "{}", weekday + 1),
        Token::OrdinalSuffix => write!(out, "{}", ordinal_suffix(u32::try_from(local.day()).unwrap_or(0))),
        Token::Weekday => write!(out, "{}", day.weekday().to_sunday_zero_offset()),
        Token::DayOfYear => write!(out, "{}", day.day_of_year() - 1),
        Token::IsoWeek => write!(out, "{:02}", day.iso_week_date().week()),
        Token::MonthName => write!(out, "{name_of_month}"),
        Token::Month2 => write!(out, "{:02}", local.month()),
        Token::MonthShort => write!(out, "{}", &name_of_month[..3]),
        Token::Month => write!(out, "{}", local.month()),
        Token::DaysInMonth => write!(out, "{}", day.days_in_month()),
        Token::LeapYear => write!(out, "{}", u8::from(day.in_leap_year())),
        Token::IsoYear => write!(out, "{}", day.iso_week_date().year()),
        Token::ExpandedYear => write!(out, "{}{:04}", if year < 0 { '-' } else { '+' }, year.unsigned_abs()),
        Token::ExpandedYearSigned => match year {
            ..0 => write!(out, "-{:04}", year.unsigned_abs()),
            10_000.. => write!(out, "+{year}"),
            _ => write!(out, "{year:04}"),
        },
        Token::Year4 => write!(out, "{}{:04}", if year < 0 { "-" } else { "" }, year.unsigned_abs()),
        Token::Year2 => write!(out, "{:02}", year.unsigned_abs() % 100),
        Token::MeridiemLower => write!(out, "{}", if hour < 12 { "am" } else { "pm" }),
        Token::MeridiemUpper => write!(out, "{}", if hour < 12 { "AM" } else { "PM" }),
        Token::Swatch => write!(out, "{:03}", (date.timestamp().rem_euclid(86_400) + 3600) * 10 / 864 % 1000),
        Token::Hour12 => write!(out, "{hour12}"),
        Token::Hour24 => write!(out, "{hour}"),
        Token::Hour12Padded => write!(out, "{hour12:02}"),
        Token::Hour24Padded => write!(out, "{hour:02}"),
        Token::Minute => write!(out, "{:02}", local.minute()),
        Token::Second => write!(out, "{:02}", local.second()),
        Token::Micro => write!(out, "{micros:06}"),
        Token::Milli => write!(out, "{:03}", micros / 1000),
        Token::ZoneName => match date.zone() {
            Zone::Utc => write!(out, "UTC"),
            Zone::Offset(offset) => write!(out, "{}", colon_offset(*offset, false)),
            Zone::Abbreviation { name, .. } => write!(out, "{name}"),
            Zone::Named(tz) => write!(out, "{}", tz.iana_name().unwrap_or("UTC")),
        },
        Token::Dst => write!(out, "{}", u8::from(date.is_dst())),
        Token::OffsetCompact => write!(out, "{}", compact_offset(offset)),
        Token::OffsetColon => write!(out, "{}", colon_offset(offset, false)),
        Token::OffsetColonZ => {
            let utc = offset == 0
                && (matches!(date.zone(), Zone::Utc | Zone::Offset(_)) || matches!(date.abbreviation(), "UTC" | "Z"));
            write!(out, "{}", colon_offset(offset, utc))
        }
        Token::ZoneAbbreviation => write!(out, "{}", date.abbreviation()),
        Token::OffsetSeconds => write!(out, "{offset}"),
        Token::Iso8601 => write!(
            out,
            "{}{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{}",
            if year < 0 { "-" } else { "" },
            year.unsigned_abs(),
            local.month(),
            local.day(),
            hour,
            local.minute(),
            local.second(),
            colon_offset(offset, false)
        ),
        Token::Rfc2822 => write!(
            out,
            "{}, {:02} {} {}{:04} {:02}:{:02}:{:02} {}",
            &name_of_day[..3],
            local.day(),
            &name_of_month[..3],
            if year < 0 { "-" } else { "" },
            year.unsigned_abs(),
            hour,
            local.minute(),
            local.second(),
            compact_offset(offset)
        ),
        Token::Timestamp => write!(out, "{}", date.timestamp()),
    };
}

/// `+02:00`, or `Z` for UTC when `z`.
fn colon_offset(offset: i32, z: bool) -> String {
    if z && offset == 0 {
        return "Z".into();
    }
    let sign = if offset < 0 { '-' } else { '+' };
    format!("{sign}{:02}:{:02}", offset.abs() / 3600, offset.abs() % 3600 / 60)
}
