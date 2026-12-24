use std::convert::Infallible;

use postcard::UnexpectedEnd;

pub type EncodeError = postcard::SerializerError<Infallible, Infallible>;

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("Invalid bytecode header")]
    InvalidHeader,

    #[error("Unsupported bytecode version: {0}")]
    UnsupportedVersion(u16),

    #[error("Deserialization failed: {0}")]
    Postcard(#[from] postcard::DeserializerError<UnexpectedEnd, Infallible>),
}
