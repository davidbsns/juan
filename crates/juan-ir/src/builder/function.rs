use index_vec::IndexVec;
use juan_span::{Span, Symbol};
use juan_types::{FunctionSignature, LocalId};

use crate::{
    BlockId, Function, Instruction, InstructionKind, LocalDecl, MachineType, Terminator,
    TerminatorKind, block::BlockBuilder,
};

pub(crate) struct FunctionBuilder {
    locals: IndexVec<LocalId, LocalDecl>,
    blocks: IndexVec<BlockId, BlockBuilder>,
    current_block: BlockId,
}

impl FunctionBuilder {
    pub fn new() -> Self {
        let mut blocks = IndexVec::new();
        let current_block = blocks.push(BlockBuilder::default());

        Self {
            locals: IndexVec::new(),
            blocks,
            current_block,
        }
    }

    pub fn new_block(&mut self) -> BlockId {
        self.blocks.push(BlockBuilder::default())
    }

    pub fn switch_to(&mut self, block: BlockId) {
        assert!(
            self.blocks.get(block).is_some(),
            "invalid basic block {block:?}"
        );

        self.current_block = block;
    }

    pub fn new_local(&mut self, ty: MachineType, span: Span) -> LocalId {
        self.locals.push(LocalDecl { ty, span })
    }

    pub fn emit(&mut self, kind: InstructionKind, span: Span) {
        let block = &mut self.blocks[self.current_block];
        assert!(block.terminator.is_none(), "block already terminated");

        block.instructions.push(Instruction { kind, span });
    }

    pub fn terminate(&mut self, kind: TerminatorKind, span: Span) {
        let block = &mut self.blocks[self.current_block];
        assert!(block.terminator.is_none(), "block already terminated");

        block.terminator = Some(Terminator { kind, span });
    }

    pub fn finish(
        self,
        name: Symbol,
        signature: FunctionSignature,
        return_type: MachineType,
        span: Span,
        return_type_span: Span,
    ) -> Function {
        Function {
            name,
            return_type,
            return_type_span,
            locals: self.locals,
            blocks: self.blocks.into_iter().map(BlockBuilder::finish).collect(),
            span,
            signature,
        }
    }
}
