use serde::{Deserialize, Serialize};

use crate::Instruction;

#[derive(Debug, Clone, Eq, PartialEq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Chunk {
    bytes: Vec<u8>,
    generation: u32,
}

#[derive(Debug, Clone, Copy)]
pub enum JumpKind {
    Always,
    IfTrue,
    IfFalse,
}

impl Default for Chunk {
    fn default() -> Self {
        Self::new()
    }
}

impl Chunk {
    pub fn new() -> Self {
        Self {
            bytes: vec![],
            generation: 1,
        }
    }

    pub fn emit_jump(&mut self, kind: JumpKind) -> usize {
        let instruction = match kind {
            JumpKind::Always => Instruction::Jump { target: 0 },
            JumpKind::IfTrue => Instruction::JumpIfTrue { target: 0 },
            JumpKind::IfFalse => Instruction::JumpIfFalse { target: 0 },
        };

        self.emit(instruction);

        self.bytes.len() - size_of::<u32>()
    }

    pub fn patch_jump(&mut self, offset: usize) {
        let target = self.bytes.len() as u32;
        let end = offset + size_of::<u32>();

        self.bytes[offset..end].copy_from_slice(&target.to_le_bytes());
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn emit(&mut self, instruction: Instruction) {
        instruction.encode(&mut self.bytes);
    }
}
