use juan_span::Span;

use crate::{FunctionDecl, SyntaxTree};

#[derive(Debug, PartialEq, Eq)]
pub struct ModuleDecl {
    pub path_span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParsedModule {
    pub tree: SyntaxTree,
    pub decl: ModuleDecl,
    pub functions: Vec<FunctionDecl>,
}
