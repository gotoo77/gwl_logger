use thiserror::Error;

#[derive(Error, Debug)]
pub enum LoggerError {
    #[error("Impossible de lire la configuration: {0}")]
    ConfigRead(#[from] std::io::Error),

    #[error("Format JSON invalide: {0}")]
    ConfigParse(#[from] serde_json::Error),

    #[error("Niveau de log invalide pour {target}: {level}")]
    InvalidLevel {
        target: &'static str,
        level: String,
    },

    #[error("Le fichier de log est activé mais aucun chemin n'est configuré")]
    MissingFilePath,

    #[error("Impossible d'ouvrir le fichier log '{path}': {source}")]
    FileOpen {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("Impossible d'écrire dans le fichier log: {0}")]
    FileWrite(#[source] std::io::Error),

    #[error("Verrou du fichier log empoisonné")]
    FileLockPoisoned,

    #[error("Logger déjà initialisé globalement")]
    AlreadyInitialized,

    #[error("Autre erreur: {0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, LoggerError>;
