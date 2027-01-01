use std::collections::HashMap;

use index_vec::IndexVec;
use juan_ast::{ExprId, ParsedModule};
use juan_span::{Span, Symbol};
use juan_types::{FunctionId, FunctionSignature, LocalId, TypeId, TypeTable};

pub mod analyzer;
mod context;
pub mod error;
mod func_analyzer;
mod inference;
mod type_resolver;

pub struct SemanticModule<'a> {
    pub ast: &'a ParsedModule,
    pub functions: IndexVec<FunctionId, SemanticFunction>,
    pub lookup: HashMap<Symbol, FunctionId>,
    pub types: TypeTable,
}

pub struct LocalInfo {
    pub name: Span,
    pub type_span: Option<Span>,
    pub type_id: TypeId,
}

pub struct SemanticFunction {
    pub expr_types: HashMap<ExprId, TypeId>,
    pub signature: FunctionSignature,
    pub bindings: HashMap<ExprId, Binding>,
    pub locals: IndexVec<LocalId, LocalInfo>,
    pub declarations: HashMap<Span, LocalId>,
}

pub enum Binding {
    Local(LocalId),
    Function(FunctionId),
}

impl<'a> SemanticModule<'a> {
    pub fn new(
        ast: &'a ParsedModule,
        functions: IndexVec<FunctionId, SemanticFunction>,
        lookup: HashMap<Symbol, FunctionId>,
        types: TypeTable,
    ) -> Self {
        Self {
            ast,
            functions,
            lookup,
            types,
        }
    }
}
