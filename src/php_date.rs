//! The subset of PHP `date()` / `DateTime::createFromFormat()` tokens the package uses.
//!
//! Tokens: `d j m n Y y H G h g i s a A`, `\x` escapes and any non-letter literal. Parsing is as
//! strict as the PHP package's: the value must read back to exactly the same text, so `2/2026`
//! is not `m/Y` and `31/02/2026` is not a date.

use crate::{Error, Result};
use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token {
    Literal(char),
    Day2,
    Day,
    Month2,
    Month,
    Year4,
    Year2,
    Hour24Padded,
    Hour24,
    Hour12Padded,
    Hour12,
    Minute,
    Second,
    MeridiemLower,
    MeridiemUpper,
}

/// A compiled PHP date pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhpDatePattern(Vec<Token>);

impl PhpDatePattern {
    /// Compile a PHP pattern.
    ///
    /// # Errors
    /// Returns [`Error::InvalidArgument`] for a token this port does not support.
    pub fn compile(pattern: &str) -> Result<Self> {
        let mut tokens = vec![];
        let mut chars = pattern.chars();
        while let Some(character) = chars.next() {
            tokens.push(match character {
                '\\' => Token::Literal(chars.next().ok_or_else(|| {
                    Error::argument("Date format ends with an incomplete escape.")
                })?),
                'd' => Token::Day2,
                'j' => Token::Day,
                'm' => Token::Month2,
                'n' => Token::Month,
                'Y' => Token::Year4,
                'y' => Token::Year2,
                'H' => Token::Hour24Padded,
                'G' => Token::Hour24,
                'h' => Token::Hour12Padded,
                'g' => Token::Hour12,
                'i' => Token::Minute,
                's' => Token::Second,
                'a' => Token::MeridiemLower,
                'A' => Token::MeridiemUpper,
                other if other.is_ascii_alphabetic() => {
                    return Err(Error::argument(format!(
                        "PHP date token \"{other}\" is not supported."
                    )));
                }
                other => Token::Literal(other),
            });
        }
        Ok(Self(tokens))
    }

    /// Format a date and time.
    pub fn format(&self, date: &NaiveDateTime) -> String {
        let hour12 = if date.hour().is_multiple_of(12) { 12 } else { date.hour() % 12 };
        let mut out = String::new();
        for token in &self.0 {
            match token {
                Token::Literal(c) => out.push(*c),
                Token::Day2 => out.push_str(&format!("{:02}", date.day())),
                Token::Day => out.push_str(&date.day().to_string()),
                Token::Month2 => out.push_str(&format!("{:02}", date.month())),
                Token::Month => out.push_str(&date.month().to_string()),
                Token::Year4 => out.push_str(&format!("{:04}", date.year())),
                Token::Year2 => out.push_str(&format!("{:02}", date.year().rem_euclid(100))),
                Token::Hour24Padded => out.push_str(&format!("{:02}", date.hour())),
                Token::Hour24 => out.push_str(&date.hour().to_string()),
                Token::Hour12Padded => out.push_str(&format!("{hour12:02}")),
                Token::Hour12 => out.push_str(&hour12.to_string()),
                Token::Minute => out.push_str(&format!("{:02}", date.minute())),
                Token::Second => out.push_str(&format!("{:02}", date.second())),
                Token::MeridiemLower => out.push_str(if date.hour() < 12 { "am" } else { "pm" }),
                Token::MeridiemUpper => out.push_str(if date.hour() < 12 { "AM" } else { "PM" }),
            }
        }
        out
    }

    /// Parse like `DateTime::createFromFormat('!' . $format, $value)` followed by the package's
    /// round-trip check: fields the pattern omits are the Unix epoch's, and an invalid date, an
    /// out-of-range part or text that does not read back identically is `None`.
    pub fn parse(&self, value: &str) -> Option<NaiveDateTime> {
        let mut rest = value;
        let (mut year, mut month, mut day) = (1970_i32, 1_u32, 1_u32);
        let (mut hour, mut minute, mut second) = (0_u32, 0_u32, 0_u32);
        let (mut hour12, mut pm) = (None::<u32>, None::<bool>);
        for token in &self.0 {
            match token {
                Token::Literal(c) => rest = rest.strip_prefix(*c)?,
                Token::Day2 | Token::Day => (day, rest) = number(rest, 2)?,
                Token::Month2 | Token::Month => (month, rest) = number(rest, 2)?,
                Token::Year4 => {
                    let (parsed, tail) = number(rest, 4)?;
                    year = i32::try_from(parsed).ok()?;
                    rest = tail;
                }
                Token::Year2 => {
                    let (parsed, tail) = number(rest, 2)?;
                    year = if parsed < 70 { 2000 } else { 1900 } + i32::try_from(parsed).ok()?;
                    rest = tail;
                }
                Token::Hour24Padded | Token::Hour24 => (hour, rest) = number(rest, 2)?,
                Token::Hour12Padded | Token::Hour12 => {
                    let (parsed, tail) = number(rest, 2)?;
                    hour12 = Some(parsed);
                    rest = tail;
                }
                Token::Minute => (minute, rest) = number(rest, 2)?,
                Token::Second => (second, rest) = number(rest, 2)?,
                Token::MeridiemLower | Token::MeridiemUpper => {
                    let head = rest.get(..2)?;
                    pm = Some(if head.eq_ignore_ascii_case("pm") {
                        true
                    } else if head.eq_ignore_ascii_case("am") {
                        false
                    } else {
                        return None;
                    });
                    rest = &rest[2..];
                }
            }
        }
        if !rest.is_empty() {
            return None;
        }
        if let Some(hour12) = hour12 {
            if !(1..=12).contains(&hour12) {
                return None;
            }
            hour = hour12 % 12 + if pm? { 12 } else { 0 };
        }
        let parsed = NaiveDate::from_ymd_opt(year, month, day)?.and_hms_opt(hour, minute, second)?;
        (self.format(&parsed) == value).then_some(parsed)
    }
}

/// One to `max` ASCII digits from the start of `text`.
fn number(text: &str, max: usize) -> Option<(u32, &str)> {
    let length = text.bytes().take(max).take_while(u8::is_ascii_digit).count();
    if length == 0 {
        return None;
    }
    Some((text[..length].parse().ok()?, &text[length..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(pattern: &str, value: &str) -> Option<String> {
        PhpDatePattern::compile(pattern)
            .unwrap()
            .parse(value)
            .map(|date| date.format("%Y-%m-%d %H:%M:%S").to_string())
    }

    #[test]
    fn parses_only_what_reads_back_identically() {
        assert_eq!(parse("d/m/Y", "10/02/2026").as_deref(), Some("2026-02-10 00:00:00"));
        assert_eq!(parse("d/m/Y", "31/02/2026"), None);
        assert_eq!(parse("m/Y", "02/2026").as_deref(), Some("2026-02-01 00:00:00"));
        assert_eq!(parse("m/Y", "2/2026"), None);
        assert_eq!(parse("d/m/y", "10/02/26").as_deref(), Some("2026-02-10 00:00:00"));
        assert_eq!(parse("d/m/Y", "10/02/2026 "), None);
    }

    #[test]
    fn reads_twelve_hour_times() {
        assert_eq!(
            parse("d/m/Y h:i a", "10/02/2026 12:05 am").as_deref(),
            Some("2026-02-10 00:05:00")
        );
        assert_eq!(
            parse("d/m/Y h:i A", "10/02/2026 01:30 PM").as_deref(),
            Some("2026-02-10 13:30:00")
        );
        assert_eq!(parse("d/m/Y h:i a", "10/02/2026 13:00 pm"), None);
    }
}
