// src/error.rs
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LoggerError {
    #[error("Impossible de lire la configuration: {0}")]
    ConfigRead(#[from] std::io::Error),

    #[error("Format JSON invalide: {0}")]
    ConfigParse(#[from] serde_json::Error),

    #[error("Impossible d'ouvrir le fichier log: {0}")]
    FileOpen(std::io::Error), // sans #[from]

    #[error("Logger déjà initialisé globalement")]
    AlreadyInitialized,

    #[error("Autre erreur: {0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, LoggerError>;
