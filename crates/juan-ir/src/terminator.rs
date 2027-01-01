use juan_span::Span;
use juan_types::{FunctionId, LocalId};

use crate::{block::BlockId, operand::Operand};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminatorKind {
    Return(Operand),

    Goto(BlockId),

    Branch {
        condition: Operand,
        then_block: BlockId,
        else_block: BlockId,
    },

    Call {
        function: FunctionId,
        arguments: Vec<Operand>,
        destination: LocalId,
        target: BlockId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Terminator {
    pub kind: TerminatorKind,
    pub span: Span,
}
