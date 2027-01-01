use std::fmt::Display;

use juan_lexer::Punctuation;
use juan_span::{Span, Symbol};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiteralKind {
    Int,
    Float,
    Str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiteralToken {
    pub kind: LiteralKind,
    pub symbol: Symbol,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Identifier(Symbol),
    Literal(LiteralToken),
    Punctuation(Punctuation),

    Newline,
    Eof,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Identifier(_) => "identifier",
            Self::Literal(lit) => match lit.kind {
                LiteralKind::Int => "integer",
                LiteralKind::Float => "float",
                LiteralKind::Str => "string",
            },
            Self::Punctuation(p) => return write!(f, "`{p}`"),
            Self::Newline => "newline",
            Self::Eof => "end of file",
        })
    }
}
