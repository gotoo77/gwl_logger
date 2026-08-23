//! Tests unitaires du type `Level` du logger.

use gwl_logger::Level;
use std::str::FromStr;

#[test]
fn test_level_from_string_names() {
    assert_eq!(Level::parse_lossy("emerg"), Level::Emerg);
    assert_eq!(Level::parse_lossy("emergency"), Level::Emerg);
    assert_eq!(Level::parse_lossy("alert"), Level::Alert);
    assert_eq!(Level::parse_lossy("crit"), Level::Crit);
    assert_eq!(Level::parse_lossy("critical"), Level::Crit);
    assert_eq!(Level::parse_lossy("error"), Level::Error);
    assert_eq!(Level::parse_lossy("err"), Level::Error);
    assert_eq!(Level::parse_lossy("warn"), Level::Warn);
    assert_eq!(Level::parse_lossy("warning"), Level::Warn);
    assert_eq!(Level::parse_lossy("notice"), Level::Notice);
    assert_eq!(Level::parse_lossy("info"), Level::Info);
    assert_eq!(Level::parse_lossy("debug"), Level::Debug);
    assert_eq!(Level::parse_lossy("trace"), Level::Trace);
    assert_eq!(Level::parse_lossy("verbose"), Level::Trace);
}

#[test]
fn test_level_from_string_numbers() {
    assert_eq!(Level::parse_lossy("0"), Level::Emerg);
    assert_eq!(Level::parse_lossy("1"), Level::Alert);
    assert_eq!(Level::parse_lossy("2"), Level::Crit);
    assert_eq!(Level::parse_lossy("3"), Level::Error);
    assert_eq!(Level::parse_lossy("4"), Level::Warn);
    assert_eq!(Level::parse_lossy("5"), Level::Notice);
    assert_eq!(Level::parse_lossy("6"), Level::Info);
    assert_eq!(Level::parse_lossy("7"), Level::Debug);
    assert_eq!(Level::parse_lossy("8"), Level::Trace);
}

#[test]
fn test_level_case_insensitive() {
    assert_eq!(Level::parse_lossy("INFO"), Level::Info);
    assert_eq!(Level::parse_lossy("InFo"), Level::Info);
    assert_eq!(Level::parse_lossy("ERROR"), Level::Error);
    assert_eq!(Level::parse_lossy("DeBuG"), Level::Debug);
}

#[test]
fn test_level_unknown_defaults_to_info_only_on_lossy_path() {
    assert_eq!(Level::parse_lossy("unknown"), Level::Info);
    assert_eq!(Level::parse_lossy(""), Level::Info);
    assert_eq!(Level::parse_lossy("999"), Level::Info);
}

#[test]
fn test_level_strict_parse_rejects_unknown_values() {
    assert_eq!(Level::from_str("info"), Ok(Level::Info));
    assert!(Level::from_str("unknown").is_err());
    assert!(Level::from_str("").is_err());
    assert!(Level::from_str("999").is_err());
}

#[test]
fn test_level_ordering() {
    assert!(Level::Emerg < Level::Alert);
    assert!(Level::Alert < Level::Crit);
    assert!(Level::Crit < Level::Error);
    assert!(Level::Error < Level::Warn);
    assert!(Level::Warn < Level::Notice);
    assert!(Level::Notice < Level::Info);
    assert!(Level::Info < Level::Debug);
    assert!(Level::Debug < Level::Trace);
}

#[test]
fn test_level_equality() {
    assert_eq!(Level::Info, Level::Info);
    assert_ne!(Level::Info, Level::Debug);
}
