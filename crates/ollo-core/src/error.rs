use thiserror::Error;

/// Typed error surface for Ollo core state, config, localization, and local stores.
#[derive(Debug, Error)]
pub enum OlloError {
    #[error("invalid locale identifier: {0}")]
    InvalidLocale(String),

    #[error("failed to parse Fluent localization resource for {locale}: {details}")]
    FluentParse { locale: String, details: String },

    #[error("invalid configuration JSON: {0}")]
    ConfigSerde(#[from] serde_json::Error),

    #[error("unsafe or invalid shelf path: {0}")]
    UnsafeShelfPath(String),

    #[error("shelf item not found: {0}")]
    ShelfItemNotFound(String),

    #[error("shelf capacity reached (max {max} items)")]
    ShelfFull { max: usize },

    #[error("shelf file exceeds maximum allowed size ({size} > {max} bytes)")]
    ShelfFileTooLarge { size: u64, max: u64 },

    #[error("storage file exceeds maximum allowed size ({size} > {max} bytes)")]
    StoragePayloadTooLarge { size: usize, max: usize },

    #[error("lyrics response exceeds maximum allowed size ({size} > {max} bytes)")]
    LyricsPayloadTooLarge { size: usize, max: usize },

    #[error("invalid lyrics JSON payload: {0}")]
    LyricsParse(String),

    #[error("I/O failure: {0}")]
    Io(#[from] std::io::Error),
}
