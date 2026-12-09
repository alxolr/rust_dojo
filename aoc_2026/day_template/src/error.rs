use nom::error::Error as NomError;
use std::fmt::Debug;
use thiserror::Error;

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("IO error: {0}")]
    FailReadFile(#[from] std::io::Error),

    #[error("Nom parse error: {0}")]
    ParseError(String),
}

impl<I: Debug> From<nom::Err<NomError<I>>> for Error {
    fn from(err: nom::Err<NomError<I>>) -> Self {
        Error::ParseError(err.to_string())
    }
}
