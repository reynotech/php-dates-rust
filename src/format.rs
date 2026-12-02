//! `date()` / `DateTime::format()`.

use crate::{
    PhpDatePattern, PhpDateTime, Zone,
    names::{DAYS, MONTHS, ordinal_suffix},
    pattern::Token,
    zone::write_offset,
};
use std::fmt;

impl PhpDatePattern {
    /// Format like `DateTime::format()`. A jiff `civil::DateTime` is read as UTC; pass a [`PhpDateTime`], a
    /// `ZonedDateTime` or a `Timestamp` to format in another zone.
    ///
    /// ```
    /// use php_dates::PhpDatePattern;
    ///
    /// let pattern = PhpDatePattern::compile("D, d M Y")?;
    /// assert_eq!(pattern.format(jiff::civil::date(2026, 2, 10).at(0, 0, 0, 0)), "Tue, 10 Feb 2026");
    /// # Ok::<(), php_dates::Error>(())
    /// ```
    #[must_use]
    pub fn format(&self, date: impl Into<PhpDateTime>) -> String {
        let date = date.into();
        // Most tokens print two or four characters.
        let mut out = String::with_capacity(self.tokens.len() * 4);
        // Writing to a `String` cannot fail.
        let _ = self.format_into(&mut out, &date);
        out
    }

    /// [`format`](Self::format) into a buffer the caller owns, appending to it. Nothing is allocated here.
    ///
    /// ```
    /// use php_dates::{PhpDatePattern, PhpDateTime};
    ///
    /// let pattern = PhpDatePattern::compile("Y-m-d")?;
    /// let date = PhpDateTime::from(jiff::civil::date(2026, 2, 10).at(0, 0, 0, 0));
    /// let mut out = String::from("day: ");
    /// pattern.format_into(&mut out, &date)?;
    /// assert_eq!(out, "day: 2026-02-10");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Only the ones `out` returns.
    pub fn format_into<W: fmt::Write + ?Sized>(&self, out: &mut W, date: &PhpDateTime) -> fmt::Result {
        self.tokens.iter().try_for_each(|token| write_token(out, *token, date))
    }

    /// The formatted date as a [`Display`](fmt::Display) value, for `format!`, `write!` or serde's `collect_str`
    /// without an intermediate `String`.
    ///
    /// ```
    /// use php_dates::{PhpDatePattern, PhpDateTime};
    ///
    /// let pattern = PhpDatePattern::compile("d/m/Y")?;
    /// let date = PhpDateTime::from(jiff::civil::date(2026, 2, 10).at(0, 0, 0, 0));
    /// assert_eq!(format!("on {}", pattern.formatted(&date)), "on 10/02/2026");
    /// # Ok::<(), php_dates::Error>(())
    /// ```
    #[must_use]
    pub fn formatted<'a>(&'a self, date: &'a PhpDateTime) -> impl fmt::Display + 'a {
        Formatted { pattern: self, date }
    }
}

struct Formatted<'a> {
    pattern: &'a PhpDatePattern,
    date: &'a PhpDateTime,
}

impl fmt::Display for Formatted<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.pattern.format_into(f, self.date)
    }
}

fn write_token<W: fmt::Write + ?Sized>(out: &mut W, token: Token, date: &PhpDateTime) -> fmt::Result {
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
    match token {
        Token::Literal(c) | Token::Escaped(c) => out.write_char(c),
        Token::Day2 => write!(out, "{:02}", local.day()),
        Token::DayShort => out.write_str(&name_of_day[..3]),
        Token::Day => write!(out, "{}", local.day()),
        Token::DayName => out.write_str(name_of_day),
        Token::IsoWeekday => write!(out, "{}", weekday + 1),
        Token::OrdinalSuffix => out.write_str(ordinal_suffix(u32::try_from(local.day()).unwrap_or(0))),
        Token::Weekday => write!(out, "{}", day.weekday().to_sunday_zero_offset()),
        Token::DayOfYear => write!(out, "{}", day.day_of_year() - 1),
        Token::IsoWeek => write!(out, "{:02}", day.iso_week_date().week()),
        Token::MonthName => out.write_str(name_of_month),
        Token::Month2 => write!(out, "{:02}", local.month()),
        Token::MonthShort => out.write_str(&name_of_month[..3]),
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
        // As C's `%02d` of `year % 100`: the sign stays, and counts in the width.
        Token::Year2 => write!(out, "{:02}", year % 100),
        Token::MeridiemLower => out.write_str(if hour < 12 { "am" } else { "pm" }),
        Token::MeridiemUpper => out.write_str(if hour < 12 { "AM" } else { "PM" }),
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
            Zone::Utc => out.write_str("UTC"),
            Zone::Offset(offset) => write_offset(out, *offset, ":"),
            Zone::Abbreviation { name, .. } => out.write_str(name),
            Zone::Named(tz) => match tz.iana_name() {
                Some(name) => out.write_str(name),
                None => write_offset(out, offset, ":"),
            },
        },
        Token::Dst => write!(out, "{}", u8::from(date.is_dst())),
        Token::OffsetCompact => write_offset(out, offset, ""),
        Token::OffsetColon => write_offset(out, offset, ":"),
        Token::OffsetColonZ => {
            let utc = offset == 0
                && (matches!(date.zone(), Zone::Utc | Zone::Offset(_)) || matches!(date.abbreviation(), "UTC" | "Z"));
            if utc { out.write_char('Z') } else { write_offset(out, offset, ":") }
        }
        Token::ZoneAbbreviation => out.write_str(date.abbreviation()),
        Token::OffsetSeconds => write!(out, "{offset}"),
        // PHP pads the year of `c` and `r` counting the sign, unlike `Y`: `-005`.
        Token::Iso8601 => {
            write!(
                out,
                "{year:04}-{:02}-{:02}T{hour:02}:{:02}:{:02}",
                local.month(),
                local.day(),
                local.minute(),
                local.second()
            )?;
            write_offset(out, offset, ":")
        }
        Token::Rfc2822 => {
            write!(
                out,
                "{}, {:02} {} {year:04} {hour:02}:{:02}:{:02} ",
                &name_of_day[..3],
                local.day(),
                &name_of_month[..3],
                local.minute(),
                local.second()
            )?;
            write_offset(out, offset, "")
        }
        Token::Timestamp => write!(out, "{}", date.timestamp()),
    }
}
