use std::collections::HashMap;

use juan_ast::{ExprId, ParsedModule};
use juan_span::Span;

use crate::types::FunctionSignature;

pub mod analyzer;
pub mod error;
mod func_analyzer;
pub mod types;

pub struct SemanticModule<'a> {
    pub ast: &'a ParsedModule,
    pub functions: Vec<SemanticFunction>,
    pub lookup: HashMap<String, FunctionId>,
}

pub struct LocalInfo {
    pub name: Span,
}

pub struct SemanticFunction {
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
    ) -> Self {
        Self {
            ast,
            functions,
            lookup,
        }
    }
}
