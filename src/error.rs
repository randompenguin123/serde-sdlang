use crate::testing;
use core::fmt::{Display, Formatter, Result as FmtResult};
use core::result::Result as ResultResult;
use serde::ser::Error as SerError;

/// An alias type for a `Result`, where the error type is `serde-sdlang::Error`.
pub type Result<T> = ResultResult<T, Error>;

/// An error representing all possible errors that can occur when serializing or deserializing SDLang.
#[expect(
    clippy::doc_markdown,
    reason = "SDLang does not need to be enclosed in backticks"
)]
#[derive(Debug)]
pub enum Error {
    /// A custom error.
    Message(String),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        testing::test! {
            forwarding(message: String) {
                let expected = message.clone();
                let actual = Error::Message(message).to_string();
                testing::assert!(expected == actual);
            }
        }

        match self {
            Self::Message(message) => write!(f, "{message}"),
        }
    }
}

impl SerError for Error {
    fn custom<T: Display>(msg: T) -> Self {
        Self::Message(msg.to_string())
    }
}
