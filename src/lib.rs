use cfg_if::cfg_if;
use chrono::Local;
use once_cell::sync::OnceCell;
use serde::Deserialize;
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

cfg_if! {
    if #[cfg(unix)] {
        use syslog::{Formatter3164, Logger as SysLogger};
    } else {
        #[allow(dead_code)]
        // Stub minimal pour Windows
        type SysLoggerStub = ();
    }
}

// === Sous-modules ===
pub mod errors;
mod macros; // ✅ rendre public ici, au lieu de l’importer + reexporter

// ✅ Réexport propre pour les utilisateurs externes
pub use errors::{LoggerError, Result};

#[cfg(feature = "ffi")]
pub mod ffi;

// === Logger global statique ===
static GLOBAL_LOGGER: OnceCell<Logger> = OnceCell::new();

impl Logger {
    pub fn init_global(cfg: LoggerConfig) -> Result<()> {
        let logger = Self::from_config("app".into(), cfg);
        GLOBAL_LOGGER
            .set(logger)
            .map_err(|_| LoggerError::AlreadyInitialized)
    }

    pub fn global() -> &'static Logger {
        GLOBAL_LOGGER
            .get()
            .expect("Logger non initialisé globalement")
    }
}

// Gestion de LoggerBuilder

pub struct LoggerBuilder {
    prog: String,
    cfg: LoggerConfig,
}

impl LoggerBuilder {
    pub fn new(prog: &str) -> Self {
        Self {
            prog: prog.to_string(),
            cfg: LoggerConfig::default(),
        }
    }

    pub fn console_level(mut self, level: &str) -> Self {
        if let Some(c) = &mut self.cfg.console {
            c.level = Some(level.to_string());
        }
        self
    }

    pub fn with_file(mut self, path: &str, level: &str) -> Self {
        if let Some(f) = &mut self.cfg.file {
            f.path = Some(path.into());
            f.enabled = true;
            f.level = Some(level.into());
        }
        self
    }

    pub fn no_color(mut self) -> Self {
        if let Some(c) = &mut self.cfg.console {
            c.facility = Some("no_color".into());
        }
        self
    }

    pub fn build(self) -> Result<Logger> {
        Ok(Logger::from_config(self.prog, self.cfg))
    }
}

impl Logger {
    pub fn builder(prog: &str) -> LoggerBuilder {
        LoggerBuilder::new(prog)
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct TargetConfig {
    pub enabled: bool,
    pub level: Option<String>,
    pub facility: Option<String>,
    pub path: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LoggerConfig {
    #[allow(dead_code)]
    pub default_level: Option<String>,
    pub timestamp_format: Option<String>,
    pub level_style: Option<String>,     // "full" ou "short"
    pub level_delimiter: Option<String>, // "[]", "{}", "()"
    pub console: Option<TargetConfig>,
    pub file: Option<TargetConfig>,
    pub syslog: Option<TargetConfig>,
    #[serde(default = "LoggerConfig::default_colors")]
    pub colors: std::collections::HashMap<String, String>,
}

impl LoggerConfig {
    pub fn default_colors() -> std::collections::HashMap<String, String> {
        use std::collections::HashMap;
        let mut c = HashMap::new();
        c.insert("emerg".into(), "\u{001b}[1;37;41m".into());
        c.insert("alert".into(), "\u{001b}[1;37;41m".into());
        c.insert("crit".into(), "\u{001b}[91m".into());
        c.insert("error".into(), "\u{001b}[91m".into());
        c.insert("warn".into(), "\u{001b}[93m".into());
        c.insert("notice".into(), "\u{001b}[94m".into());
        c.insert("info".into(), "\u{001b}[92m".into());
        c.insert("debug".into(), "\u{001b}[37m".into());
        c.insert("trace".into(), "\u{001b}[90m".into()); // gris
        c
    }
}

impl Default for LoggerConfig {
    fn default() -> Self {
        Self {
            default_level: Some("info".into()),
            timestamp_format: Some("%Y-%m-%d %H:%M:%S".into()),
            level_style: None,
            level_delimiter: None,
            console: Some(TargetConfig {
                enabled: true,
                level: Some("info".into()),
                facility: Some("color".into()),
                path: None,
            }),
            file: Some(TargetConfig {
                enabled: true,
                level: Some("debug".into()),
                facility: None,
                path: Some("/tmp/gwl_logger_default.log".into()),
            }),
            syslog: Some(TargetConfig {
                enabled: false,
                level: Some("info".into()),
                facility: Some("user".into()),
                path: None,
            }),
            colors: Self::default_colors(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Emerg = 0,
    Alert = 1,
    Crit = 2,
    Error = 3,
    Warn = 4,
    Notice = 5,
    Info = 6,
    Debug = 7,
    Trace = 8,
}

#[derive(Clone, Copy, Debug)]
pub enum LevelStyle {
    Full,
    Short,
}

impl std::str::FromStr for Level {
    type Err = ();

    fn from_str(s: &str) -> std::result::Result<Level, Self::Err> {
        Ok(match s.to_ascii_lowercase().as_str() {
            "0" | "emerg" | "emergency" => Level::Emerg,
            "1" | "alert" => Level::Alert,
            "2" | "crit" | "critical" => Level::Crit,
            "3" | "error" | "err" => Level::Error,
            "4" | "warn" | "warning" => Level::Warn,
            "5" | "notice" => Level::Notice,
            "6" | "info" | "information" => Level::Info,
            "7" | "debug" => Level::Debug,
            "8" | "trace" | "verbose" => Level::Trace,
            _ => Level::Info,
        })
    }
}

impl Level {
    pub fn parse_lossy(s: &str) -> Level {
        Self::from_str(s).unwrap_or(Level::Info)
    }

    fn as_str_full(&self) -> &'static str {
        match self {
            Level::Emerg => "EMERG",
            Level::Alert => "ALERT",
            Level::Crit => "CRIT",
            Level::Error => "ERROR",
            Level::Warn => "WARN",
            Level::Notice => "NOTICE",
            Level::Info => "INFO",
            Level::Debug => "DEBUG",
            Level::Trace => "TRACE",
        }
    }

    fn as_str_short(&self) -> &'static str {
        match self {
            Level::Emerg => "EMG",
            Level::Alert => "ALT",
            Level::Crit => "CRT",
            Level::Error => "ERR",
            Level::Warn => "WRN",
            Level::Notice => "NOT",
            Level::Info => "INF",
            Level::Debug => "DBG",
            Level::Trace => "TRC",
        }
    }

    pub fn format_with_style(&self, style: LevelStyle) -> &'static str {
        match style {
            LevelStyle::Full => self.as_str_full(),
            LevelStyle::Short => self.as_str_short(),
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Utilise ton format complet par défaut (ou short si tu veux)
        write!(f, "{}", self.as_str_full().to_lowercase())
    }
}

#[cfg(unix)]
#[derive(Clone)]
#[allow(dead_code)] // Structure préparatoire : conserver pour future intégration du support syslog natif
struct SyslogData {
    min_syslog: Level,
    writer: Option<Arc<Mutex<cfg_if_syslog::Writer>>>,
}

#[derive(Clone)]
pub struct Logger {
    prog: String,
    min_console: Level,
    min_file: Level,
    console_enabled: bool,
    file_handle: Option<Arc<Mutex<File>>>,
    color_console: bool,
    timestamp_format: Option<String>,
    level_style: Option<LevelStyle>,
    level_delimiter: Option<String>,
    colors: std::collections::HashMap<String, String>,

    #[cfg(unix)]
    syslog: Option<(Level, Option<Arc<Mutex<cfg_if_syslog::Writer>>>)>,
}

// Wrapper type pour compatibilité `cfg_if!`
// Définit un alias commun `Writer` utilisable quelle que soit la plateforme
#[allow(dead_code)] // évite le warning si non utilisé (Windows)
mod cfg_if_syslog {
    use super::*;
    cfg_if! {
        if #[cfg(unix)] {
            // Sous Unix, on garde la vraie structure syslog
            pub type Writer = SysLogger<syslog::LoggerBackend, Formatter3164>;
        } else {
            // Sous Windows : stub vide, future compatibilité Event Log
            #[allow(dead_code)]
            pub type Writer = ();
        }
    }
}

impl Logger {
    pub fn init_auto(config_override: Option<&str>) -> Result<Self> {
        let prog = std::env::args()
            .next()
            .and_then(|p| {
                std::path::Path::new(&p)
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
            })
            .unwrap_or_else(|| "gwl_app".to_string());

        // Recherche de config (priorité décroissante)
        let sources = vec![
            config_override.map(String::from),
            std::env::var("GWL_LOGGER_CONFIG").ok(),
            Some(format!("/etc/gwl_logger/{}/gwl_logger_conf.json", prog)),
            Some("gwl_logger_conf.json".into()),
        ];

        // Gestion des erreurs lors de la lecture des fichiers
        for src in sources.into_iter().flatten() {
            match std::fs::read_to_string(&src) {
                Ok(cfg) => match serde_json::from_str::<LoggerConfig>(&cfg) {
                    Ok(parsed) => return Ok(Self::from_config(prog.clone(), parsed)),
                    Err(e) => return Err(LoggerError::ConfigParse(e)),
                },
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    return Err(LoggerError::ConfigRead(e))
                }
                _ => continue,
            }
        }

        eprintln!("[gwl_logger] ⚠️ Aucun fichier de configuration trouvé — fallback sur /tmp/gwl_logger_default.log");
        Ok(Self::from_config(prog, LoggerConfig::default()))
    }

    pub fn init(prog: &str, cfg: LoggerConfig) -> Result<Self> {
        Ok(Self::from_config(prog.to_string(), cfg))
    }

    fn from_config(prog: String, cfg: LoggerConfig) -> Self {
        let default = cfg
            .default_level
            .as_ref()
            .and_then(|s| s.parse::<Level>().ok())
            .unwrap_or(Level::Info);

        // Console
        let (console_enabled, min_console, color_console) = if let Some(c) = &cfg.console {
            let color_console = !matches!(c.facility.as_deref(), Some("no_color"));
            (
                c.enabled,
                c.level
                    .as_ref()
                    .and_then(|s| s.parse::<Level>().ok())
                    .unwrap_or(default),
                color_console,
            )
        } else {
            (false, default, true)
        };

        // File
        let file_handle = cfg
            .file
            .as_ref()
            .and_then(|f| f.path.as_ref())
            .and_then(|path| OpenOptions::new().create(true).append(true).open(path).ok())
            .map(|f| Arc::new(Mutex::new(f)));

        let min_file = cfg
            .file
            .as_ref()
            .and_then(|f| f.level.as_ref())
            .and_then(|s| s.parse::<Level>().ok())
            .unwrap_or(default);

        // Syslog (Unix only)
        #[cfg(unix)]
        let syslog = {
            let mut min_syslog = default;
            let mut writer = None;

            if let Some(s) = &cfg.syslog {
                if s.enabled {
                    min_syslog = s
                        .level
                        .as_ref()
                        .and_then(|v| v.parse::<Level>().ok())
                        .unwrap_or(default);
                    writer = None; // Placeholder (future syslog impl)
                }
            }
            Some((min_syslog, writer))
        };

        #[cfg(not(unix))]
        let _syslog: Option<(Level, Option<Arc<Mutex<()>>>)> = None; // silence le warning

        Self {
            prog,
            min_console,
            min_file,
            console_enabled,
            file_handle,
            color_console,
            timestamp_format: cfg.timestamp_format,
            level_style: match cfg.level_style.as_deref() {
                Some("short") => Some(LevelStyle::Short),
                _ => Some(LevelStyle::Full),
            },
            level_delimiter: cfg.level_delimiter,
            colors: cfg.colors,

            #[cfg(unix)]
            syslog,
        }
    }

    pub fn log(&self, level: Level, msg: &str) {
        let ts_fmt = self
            .timestamp_format
            .as_deref()
            .unwrap_or("%Y-%m-%d %H:%M:%S");
        let now = Local::now().format(ts_fmt).to_string();
        let lvl = match self.level_style {
            Some(LevelStyle::Short) => level.as_str_short(),
            _ => level.as_str_full(),
        };

        let delim = self.level_delimiter.as_deref().unwrap_or("[]");
        let (open, close) = if delim.len() == 2 {
            (
                delim.chars().nth(0).unwrap_or('['),
                delim.chars().nth(1).unwrap_or(']'),
            )
        } else {
            ('[', ']')
        };

        let pid = std::process::id();
        let base = format!(
            "[{}] [{}:{}] {}{}{} {}",
            now, self.prog, pid, open, lvl, close, msg
        );

        /*
        Level::Emerg | Level::Alert | Level::Crit | Level::Error => {
                eprintln!("{color}{base}\x1b[0m");
            }
            _ => println!("{color}{base}\x1b[0m"),
        }
        */
        // Console
        if self.console_enabled && self.enabled(level, self.min_console) {
            let is_tty = atty::is(atty::Stream::Stdout);
            if self.color_console && is_tty {
                let color: &str = self
                    .colors
                    .get(&level.to_string().to_lowercase())
                    .map(String::as_str)
                    .unwrap_or("\x1b[0m");
                println!("{color}{base}\x1b[0m");
            } else {
                println!("{base}");
            }
        }

        // File
        if let Some(fh) = &self.file_handle {
            if self.enabled(level, self.min_file) {
                if let Ok(mut f) = fh.lock() {
                    let _ = writeln!(f, "{base}");
                }
            }
        }

        // Syslog (Unix only)
        cfg_if! {
            if #[cfg(unix)] {
                if let Some((min_syslog, maybe_writer)) = &self.syslog {
                    if self.enabled(level, *min_syslog) {
                        if let Some(writer_arc) = maybe_writer {
                            if let Ok(mut writer) = writer_arc.lock() {
                                let _ = match level {
                                    Level::Emerg => writer.emerg(msg),
                                    Level::Alert => writer.alert(msg),
                                    Level::Crit  => writer.crit(msg),
                                    Level::Error => writer.err(msg),
                                    Level::Warn  => writer.warning(msg),
                                    Level::Notice => writer.notice(msg),
                                    Level::Info  => writer.info(msg),
                                    Level::Debug | Level::Trace => writer.debug(msg),
                                };
                            }
                        } else {
                            // Aucun writer configuré pour l’instant (placeholder)
                            // Future: intégrer syslog::unix(Formatter3164::new())
                        }
                    }
                }
            } else {
                // 💡 Future implémentation : Windows Event Log ou ETW
            }
        }
    }

    fn enabled(&self, level: Level, min: Level) -> bool {
        level <= min
    }

    // === API conviviale ===
    pub fn emerg(&self, msg: &str) {
        self.log(Level::Emerg, msg);
    }
    pub fn alert(&self, msg: &str) {
        self.log(Level::Alert, msg);
    }
    pub fn crit(&self, msg: &str) {
        self.log(Level::Crit, msg);
    }
    pub fn error(&self, msg: &str) {
        self.log(Level::Error, msg);
    }
    pub fn warn(&self, msg: &str) {
        self.log(Level::Warn, msg);
    }
    pub fn notice(&self, msg: &str) {
        self.log(Level::Notice, msg);
    }
    pub fn info(&self, msg: &str) {
        self.log(Level::Info, msg);
    }
    pub fn debug(&self, msg: &str) {
        self.log(Level::Debug, msg);
    }
    pub fn trace(&self, msg: &str) {
        self.log(Level::Trace, msg);
    }
}
