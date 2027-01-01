use crate::{FunctionDecl, Path, SyntaxTree};

#[derive(Debug, PartialEq, Eq)]
pub struct ModuleDecl {
    pub path: Path,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParsedModule {
    pub tree: SyntaxTree,
    pub decl: ModuleDecl,
    pub functions: Vec<FunctionDecl>,
}
