use serde::{Deserialize, Serialize};

/// Where the date patterns of an application are configured: one per kind, one per purpose, and two legacy
/// settings used when nothing else is set.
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
    /// Patterns of values read and written by forms and APIs.
    pub value: DatePatterns,
    /// Patterns of filter payloads.
    pub filter: DatePatterns,
    /// Legacy date pattern, used when no other date pattern is set.
    pub date_format_solo: Option<String>,
    /// Legacy date-time pattern, used when no other date-time pattern is set.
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
