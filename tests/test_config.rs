//! **Tests unitaires de désérialisation des configurations (`LoggerConfig`, `TargetConfig`)**
//!
//! Ces tests valident la bonne compatibilité entre les structures Rust
//! et leur représentation JSON lors du chargement de configuration.
//!
//! Vérifie notamment :
//! - la désérialisation complète et minimale de `LoggerConfig`,
//! - la gestion correcte des champs optionnels de `TargetConfig`,
//! - le comportement attendu en cas de JSON invalide.

use gwl_logger::{LoggerConfig, TargetConfig};

/// 🧪 Vérifie qu’une configuration JSON complète est bien désérialisée.
#[test]
fn test_config_deserialize_full() {
    let json_str = r#"{
        "default_level": "info",
        "timestamp_format": "%Y-%m-%d %H:%M:%S",
        "console": {
            "enabled": true,
            "level": "debug",
            "facility": "color"
        },
        "file": {
            "enabled": true,
            "level": "debug",
            "path": "/tmp/test.log"
        },
        "syslog": {
            "enabled": false,
            "level": "info",
            "facility": "user"
        }
    }"#;

    let config: LoggerConfig =
        serde_json::from_str(json_str).expect("Failed to parse full JSON config");

    assert_eq!(config.default_level, Some("info".into()));
    assert_eq!(config.timestamp_format, Some("%Y-%m-%d %H:%M:%S".into()));
    assert!(config.console.is_some(), "Console config should exist");
    assert!(config.file.is_some(), "File config should exist");
    assert!(config.syslog.is_some(), "Syslog config should exist");
}

/// Vérifie qu’une configuration minimale (console seule) reste valide.
#[test]
fn test_config_deserialize_minimal() {
    let json_str = r#"{
        "console": { "enabled": true }
    }"#;

    let config: LoggerConfig =
        serde_json::from_str(json_str).expect("Failed to parse minimal JSON config");

    assert_eq!(config.default_level, None, "default_level should be None");
    assert!(config.console.is_some(), "Console should be Some");
    assert!(config.file.is_none(), "File should be None");
    assert!(config.syslog.is_none(), "Syslog should be None");
}

/// 🧱 Vérifie la gestion correcte des champs optionnels dans `TargetConfig`.
#[test]
fn test_target_config_optional_fields() {
    let json_str = r#"{ "enabled": true }"#;

    let target: TargetConfig =
        serde_json::from_str(json_str).expect("Failed to parse TargetConfig");

    assert!(target.enabled, "Enabled flag should be true");
    assert_eq!(target.level, None);
    assert_eq!(target.facility, None);
    assert_eq!(target.path, None);
}

/// 🚫 Vérifie que la désérialisation échoue pour un JSON invalide.
#[test]
fn test_config_invalid_json() {
    let json_str = r#"{ invalid json }"#;
    let result: Result<LoggerConfig, _> = serde_json::from_str(json_str);

    assert!(result.is_err(), "Parsing should fail on invalid JSON input");
}

/// ✅ Vérifie la désérialisation complète de `TargetConfig` avec tous ses champs.
#[test]
fn test_target_config_all_fields() {
    let json_str = r#"{
        "enabled": false,
        "level": "warn",
        "facility": "local0",
        "path": "/var/log/app.log"
    }"#;

    let target: TargetConfig =
        serde_json::from_str(json_str).expect("Failed to parse full TargetConfig");

    assert!(!target.enabled);
    assert_eq!(target.level, Some("warn".into()));
    assert_eq!(target.facility, Some("local0".into()));
    assert_eq!(target.path, Some("/var/log/app.log".into()));
}
