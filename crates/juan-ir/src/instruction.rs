use juan_span::Span;
use juan_types::LocalId;

use crate::operand::Rvalue;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstructionKind {
    Assign { destination: LocalId, value: Rvalue },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    pub kind: InstructionKind,
    pub span: Span,
}
