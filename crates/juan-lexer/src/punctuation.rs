use std::fmt::Display;

use crate::{
    Lexer,
    token::{Token, TokenKind},
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Punctuation {
    Dot,
    Comma,
    Colon,

    LParen,
    RParen,
    LBrace,
    RBrace,

    Eq,
    EqEq,
    Bang,
    BangEq,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    FatArrow,

    Plus,
    Minus,
    Star,
    Slash,
    Percent,
}

impl Display for Punctuation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Dot => ".",
            Self::Comma => ",",
            Self::LParen => "(",
            Self::RParen => ")",
            Self::LBrace => "{",
            Self::RBrace => "}",
            Self::Colon => ":",
            Self::Bang => "!",
            Self::Eq => "=",
            Self::EqEq => "==",
            Self::BangEq => "!=",
            Self::Less => "<",
            Self::LessEqual => "<=",
            Self::Greater => ">",
            Self::GreaterEqual => ">=",
            Self::FatArrow => "=>",
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Star => "*",
            Self::Slash => "/",
            Self::Percent => "%",
        })
    }
}

impl Lexer<'_> {
    pub(super) fn read_punctuation(&mut self, byte: &u8) -> Token {
        use crate::TokenKind::Punctuation as Punct;
        use Punctuation::*;

        let bytes = self.src.as_bytes();

        match byte {
            b'.' => self.advance(Punct(Dot)),
            b',' => self.advance(Punct(Comma)),
            b'(' => self.advance(Punct(LParen)),
            b')' => self.advance(Punct(RParen)),
            b'{' => self.advance(Punct(LBrace)),
            b'}' => self.advance(Punct(RBrace)),
            b':' => self.advance(Punct(Colon)),

            b'=' if bytes.get(self.cursor + 1) == Some(&b'>') => self.advance_pair(Punct(FatArrow)),

            b'=' => self.with_equal(Eq, EqEq),
            b'!' => self.with_equal(Bang, BangEq),
            b'<' => self.with_equal(Less, LessEqual),
            b'>' => self.with_equal(Greater, GreaterEqual),

            b'+' => self.advance(Punct(Plus)),
            b'-' => self.advance(Punct(Minus)),
            b'*' => self.advance(Punct(Star)),
            b'/' => self.advance(Punct(Slash)),
            b'%' => self.advance(Punct(Percent)),

            _ => self.read_unknown(),
        }
    }

    pub(super) fn with_equal(&mut self, single: Punctuation, pair: Punctuation) -> Token {
        if self.src.as_bytes().get(self.cursor + 1) == Some(&b'=') {
            self.advance_pair(TokenKind::Punctuation(pair))
        } else {
            self.advance(TokenKind::Punctuation(single))
        }
    }
}
