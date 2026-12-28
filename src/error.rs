//! Tipos de error centralizados para los distintos módulos de la aplicación.

use std::path::PathBuf;
use thiserror::Error;

/// Error principal del dominio y flujo de la aplicación.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Error de configuración: {0}")]
    Config(#[from] ConfigError),

    #[error("Error de exploración de directorio: {0}")]
    Scanner(#[from] ScannerError),

    #[error("Error de audio/decodificación: {0}")]
    Audio(#[from] AudioError),

    #[error("Error de clasificación: {0}")]
    Matching(#[from] MatchingError),

    #[error("Error de generación de playlist: {0}")]
    Playlist(#[from] PlaylistError),

    #[error("Error de interfaz de terminal: {0}")]
    Tui(#[from] std::io::Error),
}

/// Errores relacionados con la carga o validación de configuración.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("No se pudo leer el archivo de configuración '{path}': {source}")]
    ReadFailed {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("No se pudo parsear la configuración TOML: {0}")]
    ParseFailed(#[from] toml::de::Error),

    #[error("Valor de configuración inválido: {0}")]
    InvalidValue(String),
}

/// Errores durante la exploración del directorio musical.
#[derive(Debug, Error)]
pub enum ScannerError {
    #[error("El directorio '{0}' no existe o no es accesible")]
    InvalidDirectory(PathBuf),

    #[error("No se pudo leer el directorio '{path}': {source}")]
    ReadDirFailed {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// Errores durante la apertura o decodificación de archivos de audio.
#[derive(Debug, Error)]
pub enum AudioError {
    #[error("No se pudo abrir el archivo '{path}': {source}")]
    OpenFailed {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Formato no soportado o contenedor inválido para '{0}'")]
    UnsupportedFormat(PathBuf),

    #[error("Error de decodificación en '{path}': {message}")]
    DecodeFailed { path: PathBuf, message: String },
}

/// Errores durante la construcción de perfiles o clasificación.
#[derive(Debug, Error)]
pub enum MatchingError {
    #[error("Cantidad de playlists inválida: {0}")]
    InvalidPlaylistCount(String),

    #[error("La canción de referencia '{0}' no tiene características válidas")]
    InvalidReference(String),
}

/// Errores durante el cálculo de estadísticas o escritura de archivos M3U8.
#[derive(Debug, Error)]
pub enum PlaylistError {
    #[error("El archivo de salida '{0}' ya existe")]
    FileAlreadyExists(PathBuf),

    #[error("No se pudo escribir la playlist '{path}': {source}")]
    WriteFailed {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
