pub use crate::chunk::{Chunk, JumpKind};
pub use crate::instruction::{Instruction, Opcode};
pub use crate::module::{CompiledFunction, CompiledModule};

mod chunk;
pub mod error;
mod instruction;
mod macros;
mod module;
