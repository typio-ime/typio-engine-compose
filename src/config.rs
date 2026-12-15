use std::fs;
use std::path::Path;

use typio_engine_protocol::{SchemaDefault, SchemaField};

/// Configuration key controlling how the compose picker is triggered.
pub const KEY_TRIGGER: &str = "engines.compose.trigger";

/// How the compose engine responds to compose triggers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TriggerMode {
    /// Respond to XKB `Multi_key`, XKB dead keys, and release-triggered `Shift+Alt`.
    #[default]
    ShiftAlt,
    /// Respond only to XKB `Multi_key` and XKB dead keys; never bind `Shift+Alt`.
    MultiKey,
    /// Pass every key through unchanged without entering compose mode.
    Disabled,
}

impl TriggerMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ShiftAlt => "shift+alt",
            Self::MultiKey => "multi_key",
            Self::Disabled => "disabled",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "shift+alt" => Ok(Self::ShiftAlt),
            "multi_key" => Ok(Self::MultiKey),
            "disabled" => Ok(Self::Disabled),
            other => Err(format!(
                "{KEY_TRIGGER} must be one of 'shift+alt', 'multi_key', or 'disabled' (got '{other}')"
            )),
        }
    }

    pub const fn allows_compose(self) -> bool {
        !matches!(self, Self::Disabled)
    }

    pub const fn allows_shift_alt(self) -> bool {
        matches!(self, Self::ShiftAlt)
    }
}

/// Engine-owned runtime configuration read from `<config_dir>/core.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ComposeConfig {
    pub trigger: TriggerMode,
}

impl ComposeConfig {
    /// Schema published during `EngineHello`.
    pub fn schema() -> Vec<SchemaField> {
        vec![SchemaField {
            key: KEY_TRIGGER.to_string(),
            default: SchemaDefault::String(TriggerMode::ShiftAlt.as_str().to_string()),
            label: Some("Compose trigger".to_string()),
            section: Some("compose".to_string()),
            minimum: 0,
            maximum: 0,
            step: 0,
            options: vec![
                TriggerMode::ShiftAlt.as_str().to_string(),
                TriggerMode::MultiKey.as_str().to_string(),
                TriggerMode::Disabled.as_str().to_string(),
            ],
            runtime_property: None,
        }]
    }

    /// Load configuration from `<config_dir>/core.toml`.
    ///
    /// Missing `config_dir` or missing `core.toml` resolves to defaults.
    pub fn load_from_dir(config_dir: &str) -> Result<Self, String> {
        if config_dir.is_empty() {
            return Ok(Self::default());
        }
        let path = Path::new(config_dir).join("core.toml");
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default())
            }
            Err(error) => return Err(format!("failed to read {}: {error}", path.display())),
        };
        Self::parse_toml(&text)
    }

    /// Parse compose settings out of a `core.toml` document.
    pub fn parse_toml(text: &str) -> Result<Self, String> {
        let doc = text
            .parse::<toml_edit::DocumentMut>()
            .map_err(|error| format!("invalid core.toml: {error}"))?;
        let trigger = match doc
            .get("engines")
            .and_then(|table| table.get("compose"))
            .and_then(|table| table.get("trigger"))
        {
            None => TriggerMode::default(),
            Some(item) => {
                let raw = item
                    .as_str()
                    .ok_or_else(|| format!("{KEY_TRIGGER} must be a string"))?;
                TriggerMode::parse(raw)?
            }
        };
        Ok(Self { trigger })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_keys_stay_within_engine_namespace() {
        let schema = ComposeConfig::schema();
        assert!(!schema.is_empty());
        for field in &schema {
            assert!(
                field.key.starts_with("engines.compose."),
                "unexpected schema key {}",
                field.key
            );
        }
    }

    #[test]
    fn parse_defaults_and_valid_trigger_modes() {
        assert_eq!(
            ComposeConfig::parse_toml("").unwrap().trigger,
            TriggerMode::ShiftAlt
        );
        assert_eq!(
            ComposeConfig::parse_toml("[engines.compose]\ntrigger = \"multi_key\"\n")
                .unwrap()
                .trigger,
            TriggerMode::MultiKey
        );
        assert_eq!(
            ComposeConfig::parse_toml("[engines.compose]\ntrigger = \"DISABLED\"\n")
                .unwrap()
                .trigger,
            TriggerMode::Disabled
        );
        assert_eq!(
            ComposeConfig::parse_toml("[engines.compose]\ntrigger = \"shift+alt\"\n")
                .unwrap()
                .trigger,
            TriggerMode::ShiftAlt
        );
    }

    #[test]
    fn parse_rejects_invalid_trigger_values_and_types() {
        assert!(ComposeConfig::parse_toml("[engines.compose]\ntrigger = \"ctrl+x\"\n").is_err());
        assert!(ComposeConfig::parse_toml("[engines.compose]\ntrigger = true\n").is_err());
        assert!(ComposeConfig::parse_toml("not valid toml = [").is_err());
    }

    #[test]
    fn load_from_missing_dir_or_file_uses_defaults() {
        assert_eq!(
            ComposeConfig::load_from_dir("").unwrap(),
            ComposeConfig::default()
        );
        assert_eq!(
            ComposeConfig::load_from_dir("/nonexistent/typio-compose-test-dir").unwrap(),
            ComposeConfig::default()
        );
    }
}
