//! Tests d’intégration pour `gwl_logger`.

mod common;
use common::{make_config, setup_logger, TempLog};
use gwl_logger::{Level, Logger, LoggerConfig, LoggerError, TargetConfig};
use std::fs;
use std::path::Path;

#[test]
fn test_logger_init_with_config() {
    let (logger, _tmp) = setup_logger("init_with_config", false, "debug");

    logger.info("Test message");
    logger.debug("Debug message");
    logger.error("Error message");
}

#[test]
fn test_logger_file_creation() {
    let (logger, tmp) = setup_logger("file_creation", true, "info");

    logger.info("Test file write");
    let tmp = tmp.expect("Temp log should exist");

    assert!(tmp.exists(), "Le fichier de log n’a pas été créé");

    let content = tmp.read();
    assert!(
        content.contains("Test file write"),
        "Le contenu du log ne contient pas le message attendu:\n{}",
        content
    );
}

#[test]
fn test_logger_file_append() {
    let tmp = TempLog::new("file_append");
    let cfg = make_config(true, "info", None, Some(tmp.path()));

    let logger1 = Logger::init("file_append_1", cfg.clone()).expect("Logger 1 init failed");
    logger1.info("First message");

    let logger2 = Logger::init("file_append_2", cfg).expect("Logger 2 init failed");
    logger2.info("Second message");

    assert!(
        tmp.exists(),
        "Le fichier temporaire devrait exister après les écritures"
    );

    let content = tmp.read();
    assert!(
        content.contains("First message"),
        "Le premier message est manquant dans le log:\n{}",
        content
    );
    assert!(
        content.contains("Second message"),
        "Le second message est manquant dans le log:\n{}",
        content
    );
}

#[test]
fn test_logger_all_levels() {
    let (logger, _tmp) = setup_logger("all_levels", false, "trace");

    logger.emerg("Emergency");
    logger.alert("Alert");
    logger.crit("Critical");
    logger.error("Error");
    logger.warn("Warning");
    logger.notice("Notice");
    logger.info("Info");
    logger.debug("Debug");
    logger.trace("Trace");
}

#[test]
fn test_logger_level_filtering() {
    let (logger, tmp) = setup_logger("level_filter", true, "info");

    logger.debug("This should NOT appear");
    logger.trace("This should NOT appear");
    logger.info("This SHOULD appear");
    logger.error("This SHOULD appear");

    let tmp = tmp.expect("Temp log should exist");
    let content = fs::read_to_string(tmp.path()).unwrap();

    assert!(
        !content.contains("should NOT appear"),
        "Des messages filtrés ont été écrits dans le log:\n{}",
        content
    );
    assert!(
        content.contains("SHOULD appear"),
        "Des messages valides manquent dans le log:\n{}",
        content
    );
}

#[test]
fn test_logger_custom_timestamp() {
    let cfg = make_config(false, "info", Some("%Y/%m/%d"), None);
    let logger = Logger::init("custom_ts", cfg).expect("Logger init failed");

    logger.info("Custom timestamp format works");
}

#[test]
fn default_config_uses_platform_temp_log_path() {
    let cfg = LoggerConfig::default();
    let path = cfg
        .file
        .as_ref()
        .and_then(|file| file.path.as_deref())
        .expect("default file target should expose a path")
        .to_string();

    assert!(Path::new(&path).starts_with(std::env::temp_dir()));

    let logger = Logger::init("default_config", cfg)
        .expect("default logger config should initialize on the current platform");
    drop(logger);
    let _ = fs::remove_file(path);
}

#[test]
fn invalid_config_level_is_reported_instead_of_falling_back_to_info() {
    let cfg = LoggerConfig {
        default_level: Some("definitely-not-a-level".into()),
        file: None,
        syslog: None,
        ..LoggerConfig::default()
    };

    let error = match Logger::init("invalid_level", cfg) {
        Ok(_) => panic!("invalid level must fail logger initialization"),
        Err(error) => error,
    };

    assert!(matches!(
        error,
        LoggerError::InvalidLevel {
            target: "default_level",
            ..
        }
    ));
}

#[test]
fn enabled_file_without_path_is_reported() {
    let cfg = LoggerConfig {
        file: Some(TargetConfig {
            enabled: true,
            level: Some("debug".into()),
            facility: None,
            path: None,
        }),
        syslog: None,
        ..LoggerConfig::default()
    };

    let error = match Logger::init("missing_file_path", cfg) {
        Ok(_) => panic!("enabled file target without path must fail"),
        Err(error) => error,
    };

    assert!(matches!(error, LoggerError::MissingFilePath));
}

#[test]
fn file_open_error_is_reported() {
    let mut directory = std::env::temp_dir();
    directory.push(format!("gwl_logger_open_error_{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("test directory should be creatable");

    let cfg = LoggerConfig {
        file: Some(TargetConfig {
            enabled: true,
            level: Some("debug".into()),
            facility: None,
            path: Some(directory.to_string_lossy().into_owned()),
        }),
        syslog: None,
        ..LoggerConfig::default()
    };

    let error = match Logger::init("file_open_error", cfg) {
        Ok(_) => panic!("opening a directory as a log file must fail"),
        Err(error) => error,
    };
    let _ = fs::remove_dir_all(&directory);

    assert!(matches!(error, LoggerError::FileOpen { .. }));
}

#[test]
fn try_log_exposes_success_to_callers() {
    let (logger, _tmp) = setup_logger("try_log", false, "trace");
    logger
        .try_log(Level::Debug, "fallible log path")
        .expect("console-only try_log should succeed");
}

#[cfg(unix)]
#[test]
fn try_log_reports_file_write_failure() {
    let cfg = LoggerConfig {
        console: None,
        file: Some(TargetConfig {
            enabled: true,
            level: Some("trace".into()),
            facility: None,
            path: Some("/dev/full".into()),
        }),
        syslog: None,
        ..LoggerConfig::default()
    };
    let logger = Logger::init("write_failure", cfg).expect("/dev/full should open on Unix");

    let error = logger
        .try_log(Level::Info, "this write must fail")
        .expect_err("/dev/full must surface a write failure");

    assert!(matches!(error, LoggerError::FileWrite(_)));
}
