use std::fmt::Display;

use juan_span::Span;
use phf::phf_map;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TokenKind {
    Fn,
    Module,
    Import,
    If,
    Else,
    Let,
    Mut,

    Dot,
    Comma,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Colon,
    Bang,
    Eq,
    EqEq,
    BangEq,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    FatArrow,

    Identifier,
    Str,
    Int,
    Float,
    True,
    False,

    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    Newline,

    Eof,
}

impl Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Fn => write!(f, "fn"),
            Self::Module => write!(f, "module"),
            Self::Import => write!(f, "import"),
            Self::If => write!(f, "if"),
            Self::Else => write!(f, "else"),
            Self::Let => write!(f, "let"),
            Self::Mut => write!(f, "mut"),
            Self::Dot => write!(f, "."),
            Self::Comma => write!(f, ","),
            Self::LParen => write!(f, "("),
            Self::RParen => write!(f, ")"),
            Self::LBrace => f.write_str("{"),
            Self::RBrace => f.write_str("}"),
            Self::Colon => write!(f, ":"),
            Self::Bang => write!(f, "!"),
            Self::Eq => write!(f, "="),
            Self::EqEq => write!(f, "=="),
            Self::BangEq => write!(f, "!="),
            Self::Less => write!(f, "<"),
            Self::LessEqual => write!(f, "<="),
            Self::Greater => write!(f, ">"),
            Self::GreaterEqual => write!(f, ">="),
            Self::FatArrow => write!(f, "=>"),
            Self::Identifier => write!(f, "an identifier"),
            Self::Str => write!(f, "a string literal"),
            Self::Int => write!(f, "an integer literal"),
            Self::Float => write!(f, "a floating-point literal"),
            Self::True => write!(f, "true"),
            Self::False => write!(f, "false"),
            Self::Plus => write!(f, "+"),
            Self::Minus => write!(f, "-"),
            Self::Star => write!(f, "*"),
            Self::Slash => write!(f, "/"),
            Self::Percent => write!(f, "%"),
            Self::Newline => write!(f, "a newline"),
            Self::Eof => write!(f, "end of file"),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
}

pub static KEYWORDS: phf::Map<&'static [u8], TokenKind> = phf_map! {
    b"fn" => TokenKind::Fn,
    b"module" => TokenKind::Module,
    b"import" => TokenKind::Import,
    b"if" => TokenKind::If,
    b"else" => TokenKind::Else,
    b"true" => TokenKind::True,
    b"false" => TokenKind::False,
    b"let" => TokenKind::Let,
    b"mut" => TokenKind::Mut
};
