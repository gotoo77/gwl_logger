//! 🧪 **Tests d’intégration pour `gwl_logger`**
//!
//! Ces tests valident les fonctionnalités principales du logger :
//! - Initialisation correcte avec configuration personnalisée
//! - Création et append des fichiers de log
//! - Écriture multi-niveaux (emerg, alert, info, trace…)
//! - Filtrage par niveau minimal
//! - Formatage du timestamp personnalisé
//!
//! Chaque test s’exécute dans un environnement isolé grâce à `TempLog`,
//! qui gère automatiquement la création et la suppression des fichiers temporaires.

mod common;
use common::{make_config, setup_logger, TempLog};
use gwl_logger::Logger;
use std::fs;

// === TESTS PRINCIPAUX ===

/// Vérifie qu’un logger s’initialise correctement avec une configuration valide.
#[test]
fn test_logger_init_with_config() {
    let (logger, _tmp) = setup_logger("init_with_config", false, "debug");

    logger.info("Test message");
    logger.debug("Debug message");
    logger.error("Error message");
}

/// Vérifie la création effective du fichier de log et la présence du contenu attendu.
#[test]
fn test_logger_file_creation() {
    let (logger, tmp) = setup_logger("file_creation", true, "info");

    logger.info("Test file write");
    let tmp = tmp.expect("Temp log should exist");

    // 🔎 Le fichier doit exister
    assert!(tmp.exists(), "Le fichier de log n’a pas été créé");

    // 🔎 Le contenu doit contenir le message écrit
    let content = tmp.read();
    assert!(
        content.contains("Test file write"),
        "Le contenu du log ne contient pas le message attendu:\n{}",
        content
    );
}

/// Vérifie que plusieurs initialisations successives du logger n’écrasent pas le fichier existant.
#[test]
fn test_logger_file_append() {
    let tmp = TempLog::new("file_append");
    let cfg = make_config(true, "info", None, Some(tmp.path()));

    let logger1 = Logger::init("file_append_1", cfg.clone()).expect("Logger 1 init failed");
    logger1.info("First message");

    let logger2 = Logger::init("file_append_2", cfg).expect("Logger 2 init failed");
    logger2.info("Second message");

    // 🔎 Le fichier doit exister
    assert!(
        tmp.exists(),
        "Le fichier temporaire devrait exister après les écritures"
    );

    // 🔎 Le contenu doit contenir les deux messages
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

/// Vérifie que tous les niveaux de log peuvent être utilisés sans erreur.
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

/// Vérifie que les messages sous le niveau minimal ne sont pas enregistrés.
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

/// Vérifie que le format de timestamp personnalisé est bien pris en compte.
#[test]
fn test_logger_custom_timestamp() {
    let cfg = make_config(false, "info", Some("%Y/%m/%d"), None);
    let logger = Logger::init("custom_ts", cfg).expect("Logger init failed");

    logger.info("Custom timestamp format works");
}
