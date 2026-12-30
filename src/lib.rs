//! This is `serde-sdlang`.

/// Deserialization utilities.
pub mod de;
/// Errors.
pub mod error;
#[expect(unused, reason = "This crate is a work in progress")]
/// Serialization utilities.
pub mod ser;
#[cfg(test)]
mod testing;

// pub use de::{Serializer, from_str};
pub use error::{Error, Result};
// pub use ser::{Serializer, to_string};
