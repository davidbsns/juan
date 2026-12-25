use std::convert::Infallible;

use postcard::UnexpectedEnd;

pub type EncodeError = postcard::SerializerError<Infallible, Infallible>;

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("invalid bytecode header")]
    InvalidHeader,

    #[error("unsupported bytecode version: {0}")]
    UnsupportedVersion(u16),

    #[error("deserialization failed: {0}")]
    Postcard(#[from] postcard::DeserializerError<UnexpectedEnd, Infallible>),
}
