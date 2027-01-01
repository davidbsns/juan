use index_vec::define_index_type;

use crate::{instruction::Instruction, terminator::Terminator};

define_index_type! {
    pub struct BlockId = u32;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasicBlock {
    pub instructions: Vec<Instruction>,
    pub terminator: Terminator,
}
