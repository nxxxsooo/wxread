use thiserror::Error;

#[derive(Debug, Error)]
pub enum ContextError {
    #[error("database: {0}")]
    Db(#[from] wx_db::DbError),

    #[error("io: {0}")]
    Io(#[from] std::io::Error),

    #[error("no account found: {0}")]
    NoAccount(String),

    #[error("--key must contain exactly 32 bytes in hexadecimal")]
    InvalidKey,

    #[error("sqlite: {0}")]
    Sqlite(String),
}
