use std::collections::HashMap;

use index_vec::IndexSlice;
use juan_ast::SyntaxTree;
use juan_span::{Interner, Symbol};
use juan_types::{FunctionSignature, PrimitiveTypes, TypeTable};

use crate::{FunctionId, inference::InferType, type_resolver::TypeResolver};

pub(crate) struct AnalysisContext<'a> {
    pub ast: &'a SyntaxTree,

    pub types: &'a TypeTable,
    pub primitives: &'a PrimitiveTypes,
    pub resolver: &'a TypeResolver<'a>,

    pub interner: &'a Interner,

    pub functions: &'a HashMap<Symbol, FunctionId>,
    pub signatures: &'a IndexSlice<FunctionId, [FunctionSignature]>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum ExprContext {
    Value,
    Expected(InferType),
    Discard,
}
