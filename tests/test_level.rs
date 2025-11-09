//! **Tests unitaires du type `Level` du logger**
//!
//! Ces tests valident le bon comportement du type [`Level`] :
//!
//! - Conversion depuis des noms textuels ou numériques (`parse_lossy`)
//! - Insensibilité à la casse
//! - Gestion des valeurs inconnues (fallback sur `Info`)
//! - Ordre logique des niveaux (`Emerg` < … < `Trace`)
//! - Égalité et comparaisons simples
//!
//! Ces vérifications garantissent la cohérence entre les conventions POSIX (syslog) et la hiérarchie interne du logger.

use gwl_logger::Level;

/// 🧪 Vérifie la conversion des noms textuels classiques vers les niveaux internes.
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

/// 🔢 Vérifie la correspondance entre codes numériques (syslog) et niveaux internes.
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

/// 🔡 Vérifie que la comparaison est insensible à la casse.
#[test]
fn test_level_case_insensitive() {
    assert_eq!(Level::parse_lossy("INFO"), Level::Info);
    assert_eq!(Level::parse_lossy("InFo"), Level::Info);
    assert_eq!(Level::parse_lossy("ERROR"), Level::Error);
    assert_eq!(Level::parse_lossy("DeBuG"), Level::Debug);
}

/// ❓ Vérifie que les valeurs inconnues reviennent par défaut à `Info`.
#[test]
fn test_level_unknown_defaults_to_info() {
    assert_eq!(Level::parse_lossy("unknown"), Level::Info);
    assert_eq!(Level::parse_lossy(""), Level::Info);
    assert_eq!(Level::parse_lossy("999"), Level::Info);
}

/// ⚖️ Vérifie l’ordre logique des niveaux (`Emerg` < `Trace`).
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

/// ✅ Vérifie les comparaisons d’égalité et de différence.
#[test]
fn test_level_equality() {
    assert_eq!(Level::Info, Level::Info);
    assert_ne!(Level::Info, Level::Debug);
}
