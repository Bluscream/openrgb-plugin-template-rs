//! What this plugin stores in an OpenRGB profile.
//!
//! When the user saves a profile with this plugin ticked under "Include In Profile", OpenRGB
//! calls [`Plugin::on_profile_save`](openrgb_plugin::Plugin::on_profile_save) and stores the
//! returned JSON in the profile; loading that profile later hands the same JSON to
//! [`Plugin::on_profile_load`](openrgb_plugin::Plugin::on_profile_load).
//!
//! Rules worth keeping when you adapt this:
//! - Save per-profile behaviour only. Never connection details or secrets (URLs, tokens,
//!   passwords): profiles get copied and shared.
//! - Version the data, so a later release can still read (or knowingly skip) old profiles.
//! - Treat loaded data as untrusted: missing, older or malformed data is ignored with a log
//!   line, never a panic.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The format version written by this release.
pub const VERSION: u32 = 1;

/// The profile payload: `{"version":1,"greeting":"..."}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileData {
    /// Format version; see [`VERSION`].
    pub version: u32,
    /// The settings tab's text field.
    pub greeting: String,
}

impl ProfileData {
    /// The payload for the current state.
    #[must_use]
    pub fn new(greeting: &str) -> Self {
        Self {
            version: VERSION,
            greeting: greeting.to_owned(),
        }
    }

    /// Serializes for [`Plugin::on_profile_save`](openrgb_plugin::Plugin::on_profile_save).
    #[must_use]
    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or_default()
    }

    /// Parses what a profile stored.
    ///
    /// # Errors
    /// A message for the log when the data is absent, malformed or from an unknown version.
    pub fn from_value(data: &Value) -> Result<Self, String> {
        if data.is_null() {
            return Err("profile has no data for this plugin".into());
        }
        let parsed: Self = serde_json::from_value(data.clone())
            .map_err(|e| format!("invalid profile data: {e}"))?;
        if parsed.version != VERSION {
            return Err(format!("unsupported profile version {}", parsed.version));
        }
        Ok(parsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn round_trip() {
        let data = ProfileData::new("Hi there");
        assert_eq!(ProfileData::from_value(&data.to_value()), Ok(data));
    }

    #[test]
    fn saves_only_known_keys() {
        let value = ProfileData::new("x").to_value();
        let mut keys: Vec<&str> = value
            .as_object()
            .map(|o| o.keys().map(String::as_str).collect())
            .unwrap_or_default();
        keys.sort_unstable();
        assert_eq!(keys, ["greeting", "version"]);
        for secret in ["url", "token", "password", "key", "host", "address"] {
            assert!(!keys.contains(&secret), "{secret} must never be saved");
        }
    }

    #[test]
    fn invalid_data_is_rejected() {
        for bad in [
            Value::Null,
            json!(42),
            json!("text"),
            json!({}),
            json!({"version": 1}),
            json!({"version": 1, "greeting": 5}),
            json!({"version": 99, "greeting": "x"}),
        ] {
            assert!(ProfileData::from_value(&bad).is_err(), "accepted {bad}");
        }
    }
}
