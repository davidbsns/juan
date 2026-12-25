use std::array::TryFromSliceError;

use juan_bytecode::{Opcode, Type};
use num_enum::TryFromPrimitiveError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum VMError {
    #[error("module already loaded: {0}")]
    ModuleAlreadyLoaded(String),

    #[error("invalid function path: {0}")]
    InvalidFunctionPath(String),

    #[error("invalid module path: {0}")]
    InvalidModulePath(String),

    #[error("invalid function name: {0}")]
    InvalidFunctionName(String),

    #[error("invalid module ID: {0}")]
    InvalidModuleId(u32),

    #[error("invalid function ID: {0}")]
    InvalidFunctionId(u32),

    #[error("chunk already exists: {0}")]
    ChunkAlreadyExists(String),

    #[error("chunk doesn't exist: {0}")]
    ChunkDoesntExist(String),

    #[error("invalid Opcode: {0}")]
    InvalidOpcode(u8),

    #[error("invalid operand type: {0:?}, expected: {1:?}")]
    InvalidOperandType(Type, Type),

    #[error("stack underflow")]
    StackUnderflow,

    #[error("invalid slot: {0}")]
    InvalidSlot(usize),

    #[error("integer overflow: {0} {2} {1}")]
    IntegerOverflow(i32, i32, char),

    #[error("integer overflow: {1}{0}")]
    UnaryIntegerOverflow(i32, char),

    #[error("unexpected end of bytecode: {0}")]
    UnexpectedEndOfBytecode(usize),

    #[error("division by 0")]
    DivisionByZero,

    #[error("remainder by 0")]
    RemainderByZero,

    #[error("try from slice error: {0}")]
    TryFromSlice(#[from] TryFromSliceError),

    #[error("try from primitive opcode error: {0}")]
    TryFromPrimitiveOpcode(#[from] TryFromPrimitiveError<Opcode>),
}
