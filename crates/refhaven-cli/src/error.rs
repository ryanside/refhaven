use std::io;

use refhaven_core::CoreError;
use refhaven_scene::OrderError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Core(#[from] CoreError),
    #[error("no collection is named or has the id {0:?}")]
    NoSuchCollection(String),
    #[error("{count} collections are named {name:?}; pass one of their ids instead: {ids}")]
    AmbiguousCollection {
        name: String,
        count: usize,
        ids: String,
    },
    #[error("{0}")]
    Invalid(&'static str),
    #[error(transparent)]
    Order(#[from] OrderError),
    #[error("io: {0}")]
    Io(#[from] io::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
}
