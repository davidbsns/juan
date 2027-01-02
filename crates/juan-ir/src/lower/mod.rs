use juan_ast::SyntaxTree;
use juan_sema::{SemanticFunction, SemanticModule};
use juan_span::Interner;
use juan_types::TypeTable;

use crate::{Module, builder::FunctionBuilder};

mod control_flow;
mod expr;
mod function;
mod stmt;

pub(super) struct FunctionLowerer<'a> {
    ast: &'a SyntaxTree,
    function: SemanticFunction,
    types: &'a TypeTable,
    builder: FunctionBuilder,
}

pub fn lower(module: SemanticModule<'_>, interner: &mut Interner) -> Module {
    let SemanticModule {
        ast,
        functions,
        types,
        ..
    } = module;

    let path = ast.decl.path.to_dotted_format(interner);
    let name = interner.intern(&path);

    assert_eq!(ast.functions.len(), functions.len());

    let functions = ast
        .functions
        .iter()
        .zip(functions)
        .map(|(decl, function)| FunctionLowerer::new(&ast.tree, function, &types).lower(decl))
        .collect();

    Module {
        name,
        functions,
        types: types.into_kinds(),
    }
}
