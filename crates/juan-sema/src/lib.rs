use std::collections::HashMap;

use juan_ast::{ExprId, ParsedModule};
use juan_span::Span;
use juan_types::{FunctionSignature, TypeId, TypeTable};

pub mod analyzer;
mod context;
pub mod error;
mod func_analyzer;
mod type_resolver;

pub struct SemanticModule<'a> {
    pub ast: &'a ParsedModule,
    pub functions: Vec<SemanticFunction>,
    pub lookup: HashMap<String, FunctionId>,
    pub types: TypeTable,
}

pub struct LocalInfo {
    pub name: Span,
    pub type_span: Span,
    pub type_id: TypeId,
}

pub struct SemanticFunction {
    pub expr_types: HashMap<ExprId, TypeId>,
    pub signature: FunctionSignature,
    pub bindings: HashMap<ExprId, Binding>,
    pub locals: Vec<LocalInfo>,
    pub declarations: HashMap<Span, LocalId>,
}

pub enum Binding {
    Local(LocalId),
    Function(FunctionId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FunctionId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalId(pub u32);

impl<'a> SemanticModule<'a> {
    pub fn new(
        ast: &'a ParsedModule,
        functions: Vec<SemanticFunction>,
        lookup: HashMap<String, FunctionId>,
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
