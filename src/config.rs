use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Where the date patterns of an application are configured: one per kind, one per purpose, and two legacy
/// settings used when nothing else is set.
///
/// Deserializing ignores keys it does not know, so a typo leaves a pattern unset and the default applies. Check
/// settings people write with [`unknown_keys`](Self::unknown_keys).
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

impl DateConfig {
    /// The keys of `settings` that deserializing a [`DateConfig`] would ignore, as dotted paths (`value.date_time`).
    /// Empty when every key is known, and for settings that are not an object (deserializing those is an error).
    ///
    /// ```
    /// use php_dates::DateConfig;
    /// use serde_json::json;
    ///
    /// let settings = json!({"datetime": "Y", "value": {"date": "d/m/Y"}});
    /// assert_eq!(DateConfig::unknown_keys(&settings), ["datetime"]);
    /// ```
    #[must_use]
    pub fn unknown_keys(settings: &Value) -> Vec<String> {
        let mut unknown = vec![];
        let Some(settings) = settings.as_object() else { return unknown };
        let known = ["date", "dateTime", "month", "value", "filter", "date_format_solo", "date_format"];
        push_unknown(&mut unknown, "", settings, &known);
        for group in ["value", "filter"] {
            if let Some(patterns) = settings.get(group).and_then(Value::as_object) {
                push_unknown(&mut unknown, &format!("{group}."), patterns, &["date", "dateTime", "month"]);
            }
        }
        unknown
    }
}

fn push_unknown(unknown: &mut Vec<String>, prefix: &str, object: &Map<String, Value>, known: &[&str]) {
    let keys = object.keys().filter(|key| !known.contains(&key.as_str()));
    unknown.extend(keys.map(|key| format!("{prefix}{key}")));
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
