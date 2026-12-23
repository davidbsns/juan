/*
* Reference Text:
* module main
*
* import std.io
*
* fn main() {
*   io.println("Hello, World")
* }*/

// Maybe I should make this it's own crate? esp with building

use juan_span::Span;
use phf::phf_map;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TokenKind {
    Fn,
    Module,
    Import,

    Dot,
    Comma,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Colon,
    Equal,
    FatArrow,

    Identifier,
    Str,
    UnterminatedStr,
    Int,
    Float,

    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    Newline,

    Eof,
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
};
