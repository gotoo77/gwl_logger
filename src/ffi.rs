// src/ffi.rs

use std::ffi::CStr;
use std::os::raw::c_char;

use once_cell::sync::OnceCell;

use crate::{Logger, LoggerConfig, TargetConfig};

/// Logger global utilisé par l’API C.
static FFI_LOGGER: OnceCell<Logger> = OnceCell::new();

/// Convertit un `*const c_char` C en `Option<String>`.
fn cstr_opt(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    // to_string_lossy() = safe + tolérant UTF-8
    unsafe { Some(CStr::from_ptr(ptr).to_string_lossy().into_owned()) }
}

/// Helper: si le logger FFI est initialisé, exécute `f(logger)`.
fn with_logger<F: FnOnce(&Logger)>(f: F) {
    if let Some(logger) = FFI_LOGGER.get() {
        f(logger);
    }
}

/// Helper: conversion msg C -> Rust & appel log.
fn log_from_c(ptr: *const c_char, f: impl FnOnce(&Logger, &str)) {
    if ptr.is_null() {
        return;
    }
    let msg = unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() };
    with_logger(|logger| f(logger, &msg));
}

/// Initialise le logger côté C.
///
/// - `app_name`: nom de l’application (tag dans les logs)
/// - `level`: niveau minimum ("trace", "debug", "info", ...)
/// - `file_path`: chemin du fichier log (ou NULL / "" pour désactiver)
///
/// Retourne `true` si le logger est prêt, `false` en cas d’erreur.
#[no_mangle]
pub extern "C" fn gwl_logger_init(
    app_name: *const c_char,
    level: *const c_char,
    file_path: *const c_char,
) -> bool {
    use std::fs;
    use std::path::Path;

    let app = match cstr_opt(app_name) {
        Some(v) if !v.is_empty() => v,
        _ => return false,
    };

    let lvl = cstr_opt(level).unwrap_or_else(|| "info".to_string());
    let file = cstr_opt(file_path).filter(|s| !s.is_empty());

    // 🧩 Création automatique du dossier parent du fichier de log
    if let Some(ref path) = file {
        if let Some(parent) = Path::new(path).parent() {
            if !parent.exists() {
                match fs::create_dir_all(parent) {
                    Ok(_) => {
                        eprintln!("[INIT] 📁 Répertoire de logs créé: {}", parent.display());
                    }
                    Err(e) => {
                        eprintln!(
                            "[INIT] ⚠️ Impossible de créer le répertoire de logs '{}': {}",
                            parent.display(),
                            e
                        );
                    }
                }
            }
        }
    }

    // 🧠 Configuration du logger
    let cfg = LoggerConfig {
        default_level: Some(lvl.clone()),
        timestamp_format: Some("%Y-%m-%d %H:%M:%S".into()),
        level_style: Some("short".into()),
        level_delimiter: Some("[]".into()),
        console: Some(TargetConfig {
            enabled: true,
            level: Some(lvl.clone()),
            facility: Some("color".into()),
            path: None,
        }),
        file: file.map(|path| TargetConfig {
            enabled: true,
            level: Some(lvl.clone()),
            facility: None,
            path: Some(path),
        }),
        syslog: None,
        ..LoggerConfig::default()
    };

    match Logger::init(&app, cfg) {
        Ok(logger) => {
            let _ = FFI_LOGGER.set(logger);
            true
        }
        Err(e) => {
            eprintln!("[INIT] ❌ Échec d'initialisation du logger: {}", e);
            false
        }
    }
}

// --- Wrappers de niveau pour l’API C ---

#[no_mangle]
pub extern "C" fn gwl_logger_emerg(msg: *const c_char) {
    log_from_c(msg, |l, m| l.emerg(m));
}

#[no_mangle]
pub extern "C" fn gwl_logger_alert(msg: *const c_char) {
    log_from_c(msg, |l, m| l.alert(m));
}

#[no_mangle]
pub extern "C" fn gwl_logger_crit(msg: *const c_char) {
    log_from_c(msg, |l, m| l.crit(m));
}

#[no_mangle]
pub extern "C" fn gwl_logger_error(msg: *const c_char) {
    log_from_c(msg, |l, m| l.error(m));
}

#[no_mangle]
pub extern "C" fn gwl_logger_warn(msg: *const c_char) {
    log_from_c(msg, |l, m| l.warn(m));
}

#[no_mangle]
pub extern "C" fn gwl_logger_notice(msg: *const c_char) {
    log_from_c(msg, |l, m| l.notice(m));
}

#[no_mangle]
pub extern "C" fn gwl_logger_info(msg: *const c_char) {
    log_from_c(msg, |l, m| l.info(m));
}

#[no_mangle]
pub extern "C" fn gwl_logger_debug(msg: *const c_char) {
    log_from_c(msg, |l, m| l.debug(m));
}

#[no_mangle]
pub extern "C" fn gwl_logger_trace(msg: *const c_char) {
    log_from_c(msg, |l, m| l.trace(m));
}

/// API de fermeture pour C (actuellement no-op).
/// Utile si plus tard tu ajoutes du flush explicite.
#[no_mangle]
pub extern "C" fn gwl_logger_close() {
    // Rien pour l’instant : OnceCell ne se "désinitialise" pas.
    // Si besoin: ajouter un flush sur file_handle/syslog.
}
