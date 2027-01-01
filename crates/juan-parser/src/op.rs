use juan_ast::{BinaryOp, UnaryOp};
use juan_lexer::Punctuation;

use crate::{Parser, lexer::token::TokenKind};

impl Parser<'_, '_> {
    pub(super) fn current_binary_op(&self) -> Option<BinaryOp> {
        Some(match self.current_token.kind {
            TokenKind::Punctuation(Punctuation::Plus) => BinaryOp::Add,
            TokenKind::Punctuation(Punctuation::Minus) => BinaryOp::Sub,
            TokenKind::Punctuation(Punctuation::Star) => BinaryOp::Mul,
            TokenKind::Punctuation(Punctuation::Slash) => BinaryOp::Div,
            TokenKind::Punctuation(Punctuation::Percent) => BinaryOp::Rem,
            TokenKind::Punctuation(Punctuation::EqEq) => BinaryOp::Eq,
            TokenKind::Punctuation(Punctuation::BangEq) => BinaryOp::Ne,
            TokenKind::Punctuation(Punctuation::Less) => BinaryOp::Lt,
            TokenKind::Punctuation(Punctuation::LessEqual) => BinaryOp::Le,
            TokenKind::Punctuation(Punctuation::Greater) => BinaryOp::Gt,
            TokenKind::Punctuation(Punctuation::GreaterEqual) => BinaryOp::Ge,
            _ => return None,
        })
    }

    pub(super) fn current_unary_op(&self) -> Option<UnaryOp> {
        match self.current_token.kind {
            TokenKind::Punctuation(Punctuation::Minus) => Some(UnaryOp::Neg),
            TokenKind::Punctuation(Punctuation::Bang) => Some(UnaryOp::Not),
            _ => None,
        }
    }
}
