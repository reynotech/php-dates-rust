//! PHP date patterns for Rust.
//!
//! [`PhpDatePattern`] formats like `DateTime::format()` and parses like `DateTime::createFromFormat()`, in English,
//! with [`PhpDateTime`] and [`Zone`] for time zones. [`formats`] resolves which pattern applies from a
//! [`DateConfig`] and exports patterns to Day.js.

mod config;
mod error;
mod format;
pub mod formats;
mod names;
mod parse;
mod pattern;
mod zone;

pub use config::{DateConfig, DatePatterns};
pub use error::{Error, Result};
pub use formats::{Kind, Purpose};
pub use parse::ParseError;
pub use pattern::PhpDatePattern;
pub use zone::{PhpDateTime, Zone};
