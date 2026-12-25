//! Account resolution and display helpers for an explicitly selected offline copy.

mod account;
mod contact;
mod error;
mod fts_tokenizer;
pub mod tokenizer;
mod visibility;

pub use account::AccountContext;
pub use contact::{ContactResolver, Direction};
pub use error::ContextError;
pub use fts_tokenizer::{
    open_fts_connection, open_fts_connection_with_key, register_mm_fts_tokenizer,
};
pub use visibility::VisibilityIndex;
