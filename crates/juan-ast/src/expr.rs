use juan_span::{Span, Symbol};
use la_arena::Idx;

use crate::{BinaryOp, Stmt, UnaryOp};

pub type ExprId = Idx<ExprNode>;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Literal {
    Int(u128),
    Bool(bool),
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Expr {
    Literal(Literal),
    Identifier(Symbol),
    BinaryOp {
        op: BinaryOp,
        left: ExprId,
        right: ExprId,
    },
    UnaryOp {
        op: UnaryOp,
        operand: ExprId,
    },
    Block {
        statements: Vec<Stmt>,
        tail: Option<ExprId>,
    },
    Call {
        callee: ExprId,
        args: Vec<ExprId>,
    },
    If {
        condition: ExprId,
        then_branch: ExprId,
        else_branch: Option<ExprId>,
    },
    Group {
        inner: ExprId,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct ExprNode {
    pub expr: Expr,
    pub span: Span,
}
