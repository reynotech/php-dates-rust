use serde::{Deserialize, Serialize};

/// The date patterns of the package: `config('query_builder_custom.dates')` plus the two legacy
/// `config('app.date_format*')` settings the PHP casts fall back to.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DateConfig {
    /// Display pattern for dates.
    pub date: Option<String>,
    /// Display pattern for date-times.
    #[serde(rename = "dateTime")]
    pub date_time: Option<String>,
    /// Display pattern for month/year.
    pub month: Option<String>,
    /// Patterns of cast form values.
    pub value: DatePatterns,
    /// Patterns of filter payloads.
    pub filter: DatePatterns,
    /// Legacy date pattern (`app.date_format_solo`).
    pub date_format_solo: Option<String>,
    /// Legacy date-time pattern (`app.date_format`).
    pub date_format: Option<String>,
}

/// One pattern per kind.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DatePatterns {
    /// Date pattern.
    pub date: Option<String>,
    /// Date-time pattern.
    #[serde(rename = "dateTime")]
    pub date_time: Option<String>,
    /// Month/year pattern.
    pub month: Option<String>,
}
