use juan_span::Span;

use crate::{ExprId, TypeRef};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum Stmt {
    ExprStmt(ExprId),
    VariableDecl {
        name: Span,
        span: Span,
        var_type: Option<TypeRef>,
        value: ExprId,
    },
}
