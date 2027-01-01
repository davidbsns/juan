use juan_span::{Ident, Span};

use crate::{ExprId, TypeRef};

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ParamDecl {
    pub name: Ident,
    pub span: Span,
    pub ty: TypeRef,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct FunctionDecl {
    pub name: Ident,
    pub span: Span,
    pub body: ExprId,
    pub return_type: Option<TypeRef>,
    pub params: Vec<ParamDecl>,
}
