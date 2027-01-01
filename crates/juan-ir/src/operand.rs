use juan_ast::{BinaryOp, UnaryOp};
use juan_types::LocalId;

use crate::constant::Constant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    Local(LocalId),
    Constant(Constant),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rvalue {
    Use(Operand),

    Binary {
        op: BinaryOp,
        lhs: Operand,
        rhs: Operand,
    },

    Unary {
        op: UnaryOp,
        operand: Operand,
    },
}
