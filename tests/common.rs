//! **Module commun de tests pour `gwl_logger`**
//!
//! Ce module fournit des utilitaires pour les tests d’intégration :
//!
//! - [`TempLog`] : gère automatiquement un fichier temporaire (création, suppression automatique).
//! - [`make_config`] : génère une configuration standardisée de `LoggerConfig` pour les tests.
//! - [`setup_logger`] : crée un logger prêt à l’emploi avec ou sans fichier, pour un test donné.
//!
//! Ces helpers permettent d’éviter la duplication de code entre les différents fichiers de tests.
//!
//! # Exemple
//! ```rust
//! use common::{setup_logger};
//!
//! #[test]
//! fn example_test() {
//!     let (logger, tmp) = setup_logger("example", true, "debug");
//!     logger.info("Hello test");
//!     assert!(tmp.unwrap().exists());
//! }
//! ```

use gwl_logger::{Logger, LoggerConfig, TargetConfig};
use std::{fs, path::Path};

/// 🔧 Gère automatiquement un fichier de log temporaire.
///
/// - Crée un fichier dans le répertoire temporaire du système.
/// - Supprime automatiquement le fichier à la fin du test (`Drop`).
/// - Fournit des méthodes utilitaires (`exists`, `read`, `path`).
pub struct TempLog {
    path: String,
}

impl TempLog {
    /// Crée un fichier temporaire unique, et le nettoie s’il existe déjà.
    pub fn new(name: &str) -> Self {
        let mut path = std::env::temp_dir();
        path.push(format!("gwl_test_{}.log", name));
        let path_str = path.to_string_lossy().into_owned();

        // Supprimer l’ancien fichier s’il existait
        let _ = fs::remove_file(&path_str);
        println!("🧪 Using temp log file: {}", path_str);

        Self { path: path_str }
    }

    /// Retourne le chemin complet du fichier temporaire.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Vérifie si le fichier existe (utile dans les assertions).
    pub fn exists(&self) -> bool {
        Path::new(&self.path).exists()
    }

    /// Lit le contenu du fichier (retourne une chaîne vide si erreur).
    pub fn read(&self) -> String {
        fs::read_to_string(&self.path).unwrap_or_default()
    }
}

impl Drop for TempLog {
    /// Supprime le fichier temporaire en fin de vie.
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
        println!("🧹 Cleaned temp log: {}", self.path);
    }
}

/// 🧱 Fabrique une configuration standardisée de `LoggerConfig`.
///
/// # Paramètres
/// - `to_file` → active l’écriture dans un fichier si `true`
/// - `level` → niveau minimal du logger (`info`, `debug`, etc.)
/// - `timestamp` → format optionnel pour les timestamps
/// - `path` → chemin du fichier de log (si applicable)
///
/// # Exemple
/// ```rust
/// let cfg = make_config(true, "debug", Some("%H:%M:%S"), Some("/tmp/test.log"));
/// ```
pub fn make_config(
    to_file: bool,
    level: &str,
    timestamp: Option<&str>,
    path: Option<&str>,
) -> LoggerConfig {
    LoggerConfig {
        default_level: Some(level.to_string()),
        timestamp_format: timestamp.map(|s| s.to_string()),
        level_style: None,
        level_delimiter: None,
        console: Some(TargetConfig {
            enabled: !to_file,
            level: Some(level.to_string()),
            facility: Some("no_color".to_string()),
            path: None,
        }),
        file: if to_file {
            Some(TargetConfig {
                enabled: true,
                level: Some(level.to_string()),
                facility: None,
                path: path.map(|p| p.to_string()),
            })
        } else {
            None
        },
        syslog: None,
        ..Default::default()
    }
}

/// 🚀 Crée un logger prêt à l’emploi pour un test donné.
///
/// Retourne :
/// - un [`Logger`] initialisé et opérationnel
/// - un [`TempLog`] optionnel (si `to_file` est activé)
///
/// # Exemple
/// ```rust
/// let (logger, tmp) = setup_logger("integration", true, "info");
/// logger.info("Hello logs!");
/// assert!(tmp.unwrap().exists());
/// ```
pub fn setup_logger(name: &str, to_file: bool, level: &str) -> (Logger, Option<TempLog>) {
    let tmp = if to_file {
        Some(TempLog::new(name))
    } else {
        None
    };

    let cfg = make_config(
        to_file,
        level,
        Some("%Y-%m-%d %H:%M:%S"),
        tmp.as_ref().map(|t| t.path()),
    );

    // ✅ Unwrap immédiat pour les tests : fail fast si configuration invalide
    (Logger::init(name, cfg).expect("Logger init failed"), tmp)
}
