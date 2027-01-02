use index_vec::IndexVec;
use juan_span::{Span, Symbol};
use juan_types::{FunctionSignature, LocalId};

use crate::{
    block::{BasicBlock, BlockId},
    ty::MachineType,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalDecl {
    pub ty: MachineType,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: Symbol,
    pub return_type: MachineType,
    pub return_type_span: Span,
    pub locals: IndexVec<LocalId, LocalDecl>,
    pub blocks: IndexVec<BlockId, BasicBlock>,
    pub span: Span,
    pub signature: FunctionSignature,
}
