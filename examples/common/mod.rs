use gwl_logger::{Logger, LoggerConfig, Result, TargetConfig};

/// Fabrique un logger complet, prêt à l’emploi.
///
/// # Arguments
/// - `name` : nom du logger / binaire
/// - `level` : niveau minimal global ("info", "debug", "trace", etc.)
/// - `style` : "full" ou "short"
/// - `delimiter` : "[]", "{}", "()"
/// - `timestamp` : format chrono (ex: "%Y-%m-%d %H:%M:%S")
/// - `file_enabled` : si `true`, écrit aussi dans un fichier `/tmp/<name>.log`
/// - `syslog_enabled` : si `true`, active la sortie syslog (Unix uniquement)
/// - `facility_console` : "color" ou "no_color"
pub fn make_logger(
    name: &str,
    level: &str,
    style: &str,
    delimiter: &str,
    timestamp: &str,
    file_enabled: bool,
    syslog_enabled: bool,
    facility_console: &str,
) -> Result<Logger> {
    let mut cfg = LoggerConfig::default();
    cfg.default_level = Some(level.into());
    cfg.level_style = Some(style.into());
    cfg.level_delimiter = Some(delimiter.into());
    cfg.timestamp_format = Some(timestamp.into());

    // --- Console ---
    cfg.console = Some(TargetConfig {
        enabled: true,
        level: Some(level.into()),
        facility: Some(facility_console.into()),
        path: None,
    });

    // --- Fichier ---
    cfg.file = if file_enabled {
        Some(TargetConfig {
            enabled: true,
            level: Some(level.into()),
            facility: None,
            path: Some(format!("/tmp/{}.log", name)),
        })
    } else {
        None
    };

    // --- Syslog ---
    cfg.syslog = if syslog_enabled {
        Some(TargetConfig {
            enabled: true,
            level: Some(level.into()),
            facility: Some("user".into()),
            path: None,
        })
    } else {
        None
    };

    Logger::init(name, cfg)
}
