use std::array::TryFromSliceError;

use juan_bytecode::{Opcode, Type};
use num_enum::TryFromPrimitiveError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum VMError {
    #[error("Module already loaded: {0}")]
    ModuleAlreadyLoaded(String),

    #[error("Invalid function path: {0}")]
    InvalidFunctionPath(String),

    #[error("Invalid module path: {0}")]
    InvalidModulePath(String),

    #[error("Invalid function name: {0}")]
    InvalidFunctionName(String),

    #[error("Invalid module ID: {0}")]
    InvalidModuleId(u32),

    #[error("Invalid function ID: {0}")]
    InvalidFunctionId(u32),

    #[error("Chunk already exists: {0}")]
    ChunkAlreadyExists(String),

    #[error("Chunk doesn't exist: {0}")]
    ChunkDoesntExist(String),

    #[error("Invalid Opcode: {0}")]
    InvalidOpcode(u8),

    #[error("Invalid operand type: {0:?}, expected: {1:?}")]
    InvalidOperandType(Type, Type),

    #[error("Stack underflow")]
    StackUnderflow,

    #[error("Invalid Slot: {0}")]
    InvalidSlot(usize),

    #[error("Integer overflow: {0} {2} {1}")]
    IntegerOverflow(i32, i32, char),

    #[error("Integer overflow: {1}{0}")]
    UnaryIntegerOverflow(i32, char),

    #[error("Unexpected End of Bytecode: {0}")]
    UnexpectedEndOfBytecode(usize),

    #[error("Division by 0")]
    DivisionByZero,

    #[error("Remainder by 0")]
    RemainderByZero,

    #[error("Try from slice error: {0}")]
    TryFromSlice(#[from] TryFromSliceError),

    #[error("Try from primitive opcode error: {0}")]
    TryFromPrimitiveOpcode(#[from] TryFromPrimitiveError<Opcode>),
}
