use juan_span::{Ident, Span};

use crate::{ExprId, TypeRef};

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Stmt {
    ExprStmt(ExprId),
    VariableDecl {
        name: Ident,
        span: Span,
        var_type: Option<TypeRef>,
        value: ExprId,
    },
}
