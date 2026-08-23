/// Macros ergonomiques pour le logging à la Winston.js.
/// Permet d'utiliser la syntaxe format! directement avec le logger.
#[macro_export]
macro_rules! gwl_log {
    ($logger:expr, $level:expr, $($arg:tt)*) => {
        $logger.log($level, &format!($($arg)*))
    };
}

/// Log niveau EMERG
#[macro_export]
macro_rules! gwl_emerg {
    ($logger:expr, $($arg:tt)*) => {
        $logger.emerg(&format!($($arg)*))
    };
}

/// Log niveau ALERT
#[macro_export]
macro_rules! gwl_alert {
    ($logger:expr, $($arg:tt)*) => {
        $logger.alert(&format!($($arg)*))
    };
}

/// Log niveau CRIT
#[macro_export]
macro_rules! gwl_crit {
    ($logger:expr, $($arg:tt)*) => {
        $logger.crit(&format!($($arg)*))
    };
}

/// Log niveau ERROR
#[macro_export]
macro_rules! gwl_error {
    ($logger:expr, $($arg:tt)*) => {
        $logger.error(&format!($($arg)*))
    };
}

/// Log niveau WARN
#[macro_export]
macro_rules! gwl_warn {
    ($logger:expr, $($arg:tt)*) => {
        $logger.warn(&format!($($arg)*))
    };
}

/// Log niveau NOTICE
#[macro_export]
macro_rules! gwl_notice {
    ($logger:expr, $($arg:tt)*) => {
        $logger.notice(&format!($($arg)*))
    };
}

/// Log niveau INFO
#[macro_export]
macro_rules! gwl_info {
    ($logger:expr, $($arg:tt)*) => {
        $logger.info(&format!($($arg)*))
    };
}

/// Log niveau DEBUG
#[macro_export]
macro_rules! gwl_debug {
    ($logger:expr, $($arg:tt)*) => {
        $logger.debug(&format!($($arg)*))
    };
}

/// Log niveau TRACE
#[macro_export]
macro_rules! gwl_trace {
    ($logger:expr, $($arg:tt)*) => {
        $logger.trace(&format!($($arg)*))
    };
}

/// ```
/// use gwl_logger::{gwl_logger, gwl_info, LoggerConfig, TargetConfig};
///
/// let config = LoggerConfig {
///     default_level: Some("info".into()),
///     console: Some(TargetConfig {
///         enabled: true,
///         level: Some("info".into()),
///         facility: Some("no_color".into()),
///         path: None,
///     }),
///     file: None,
///     syslog: None,
///     ..Default::default()
/// };
///
/// let logger = gwl_logger!("demo", config);
/// gwl_info!(logger, "Application démarrée !");
/// ```
#[macro_export]
macro_rules! gwl_logger {
    ($name:expr, $cfg:expr) => {
        $crate::Logger::init($name, $cfg).expect("❌ Logger initialization failed")
    };
}

#[cfg(test)]
mod tests {
    use crate::{LoggerConfig, TargetConfig};

    #[test]
    fn test_macros() {
        let config = LoggerConfig {
            default_level: Some("trace".into()),
            timestamp_format: Some("%Y-%m-%d %H:%M:%S".into()),
            console: Some(TargetConfig {
                enabled: true,
                level: Some("trace".into()),
                facility: Some("color".into()),
                path: None,
            }),
            file: None,
            syslog: None,
            ..Default::default()
        };

        // Utilise la macro d init ici
        let logger = gwl_logger!("test", config);

        // Test toutes les macros
        gwl_emerg!(logger, "Emergency: code {}", 911);
        gwl_alert!(logger, "Alert: user {} blocked", "admin");
        gwl_crit!(logger, "Critical: disk at {}%", 95);
        gwl_error!(logger, "Error processing order {}", 12345);
        gwl_warn!(logger, "Warning: {} attempts left", 3);
        gwl_notice!(logger, "Notice: {} logged in", "user");
        gwl_info!(logger, "Info: Server started on port {}", 8080);
        gwl_debug!(logger, "Debug: Value is {}", 42);
        gwl_trace!(logger, "Trace: Function {} called", "main");
    }
}
