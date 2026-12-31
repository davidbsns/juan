use std::convert::Infallible;

use juan_types::TypeId;
use postcard::UnexpectedEnd;
use thiserror::Error;

pub type EncodeError = postcard::SerializerError<Infallible, Infallible>;

#[derive(Debug, Error)]
pub enum DecodeError {
    #[error("unknown type ID {} in function signature", .0.index())]
    InvalidTypeId(TypeId),

    #[error("invalid bytecode header")]
    InvalidHeader,

    #[error("unsupported bytecode version: {0}")]
    UnsupportedVersion(u16),

    #[error("deserialization failed: {0}")]
    Postcard(#[from] postcard::DeserializerError<UnexpectedEnd, Infallible>),
}

#[derive(Debug, Error)]
pub enum InstructionError {
    #[error("unexpected end of instruction")]
    UnexpectedEnd,

    #[error("invalid opcode: {0}")]
    InvalidOpcode(u8),
}
