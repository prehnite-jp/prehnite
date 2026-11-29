use strum::EnumIs;
use thiserror::Error;
use tokio::task::JoinError;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug, EnumIs)]
pub enum Error {
    #[error("DatabaseError: {0}")]
    DatabaseError(#[from] sqlx::Error),
    #[error("MigrationError: {0}")]
    MigrationError(#[from] sqlx::migrate::MigrateError),
    #[error("Tantivy Error: {0}")]
    TantivyError(#[from] tantivy::TantivyError),
    #[error("SerdeJson Error: {0}")]
    SerdeJsonError(#[from] serde_json::Error),
    #[error("The data manager has already been closed.")]
    DataManagerClosed,
    #[error("prehnite id was missing on metadata table")]
    PrehniteIdMissing,
    #[error("TimeBridgeError: {0}")]
    TimeBridgeError(#[from] prehnite_shared::time::TimeBridgeError),
    #[error("FailedToParseTantivyQuery: {0}")]
    TantivyQueryParseError(#[from] tantivy::query::QueryParserError),
    #[error("FailedToParseTantivyQuery: {0}")]
    TantivyQueryParseErrorQueryGrammar(String),
    #[error("FailedToOpenIndexDirectory: {0}")]
    TantivyOpenDirError(#[from] tantivy::directory::error::OpenDirectoryError),
    #[error("IoError: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Tag {0} is missing.")]
    MissingTag(String),
    #[error("jiff error: {0}")]
    JiffError(#[from] jiff::Error),
    #[error("managed item is already deleted")]
    ManagedItemDeleted,
    // データマネージャは開かれていません。
    #[error("global data manager is not opened")]
    GlobalDataManagerNotOpened,
    #[error("tokio join error: {0}")]
    TokioJoinError(#[from] JoinError),
}
