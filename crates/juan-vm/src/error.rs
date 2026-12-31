use std::array::TryFromSliceError;

use juan_bytecode::Opcode;
use juan_types::{FunctionId, ModuleId, TypeKind};
use num_enum::TryFromPrimitiveError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum VMError {
    #[error("module already loaded: {0}")]
    ModuleAlreadyLoaded(String),

    #[error("module not found: {0}")]
    ModuleNotFound(String),

    #[error("invalid function path: {0}")]
    InvalidFunctionPath(String),

    #[error("function not found: {name} in module {module}")]
    FunctionNotFound { module: String, name: String },

    #[error("invalid module ID: {}", .0.index())]
    InvalidModuleId(ModuleId),

    #[error("invalid function ID: {}", .0.index())]
    InvalidFunctionId(FunctionId),

    #[error("invalid operand type: {got}, expected: {expected}")]
    InvalidOperandType { expected: TypeKind, got: TypeKind },

    #[error("stack underflow")]
    StackUnderflow,

    #[error("call frame underflow")]
    CallFrameUnderflow,

    #[error("invalid jump target: {target} (bytecode length {len})")]
    InvalidJumpTarget { target: usize, len: usize },

    #[error("argument count mismatch: expected {expected}, found {got}")]
    ArityMismatch { expected: u32, got: u32 },

    #[error("invalid slot: {0}")]
    InvalidSlot(usize),

    #[error("integer overflow: {lhs} {op_char} {rhs}")]
    IntegerOverflow { lhs: i32, op_char: char, rhs: i32 },

    #[error("integer overflow: {op_char}{operand}")]
    UnaryIntegerOverflow { op_char: char, operand: i32 },

    #[error("unexpected end of bytecode at offset {0}")]
    UnexpectedEndOfBytecode(usize),

    #[error("division by 0")]
    DivisionByZero,

    #[error("remainder by 0")]
    RemainderByZero,

    #[error(transparent)]
    TryFromSlice(#[from] TryFromSliceError),

    #[error("try from primitive opcode error: {0}")]
    TryFromPrimitiveOpcode(#[from] TryFromPrimitiveError<Opcode>),
}
