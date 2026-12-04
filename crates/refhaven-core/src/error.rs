use std::fmt;

use refhaven_scene::{BlobHash, CollectionId, RefId};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("sqlite: {0}")]
    Sqlite(rusqlite::Error),
    #[error("invalid image: {0}")]
    InvalidImage(String),
    #[error("image is {byte_size} bytes, over the {max_bytes}-byte limit")]
    ImageTooLarge { byte_size: usize, max_bytes: usize },
    #[error("invalid {field}: {reason}")]
    InvalidField {
        field: &'static str,
        reason: &'static str,
    },
    #[error("{0} not found")]
    NotFound(Entity),
    #[error("blob {0} is missing from the blob store")]
    BlobMissing(BlobHash),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("stored value failed to parse: {0}")]
    Parse(String),
    #[error("database schema version {0} is not supported by this build")]
    UnsupportedSchema(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entity {
    Ref(RefId),
    Collection(CollectionId),
}

impl fmt::Display for Entity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ref(id) => write!(f, "ref {id}"),
            Self::Collection(id) => write!(f, "collection {id}"),
        }
    }
}

impl From<rusqlite::Error> for CoreError {
    fn from(error: rusqlite::Error) -> Self {
        match error {
            rusqlite::Error::FromSqlConversionFailure(_, _, cause) => {
                Self::Parse(cause.to_string())
            }
            other => Self::Sqlite(other),
        }
    }
}

pub(crate) const fn invalid(field: &'static str, reason: &'static str) -> CoreError {
    CoreError::InvalidField { field, reason }
}
