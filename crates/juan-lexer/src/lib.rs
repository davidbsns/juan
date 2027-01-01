mod cursor;
pub mod error;
mod identifier;
mod number;
mod string;
pub mod tokens;

use juan_diagnostics::error::SpannedError;
use juan_span::Span;

use crate::{
    error::LexerError,
    tokens::{Token, TokenKind},
};

pub struct Lexer<'a> {
    src: &'a str,
    cursor: usize,
}

pub type LexerResult<T> = Result<T, SpannedError<LexerError>>;

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self { src, cursor: 0 }
    }

    pub fn next_token(&mut self) -> LexerResult<Token> {
        self.skip_whitespace();

        let bytes = self.src.as_bytes();
        let current_byte = bytes.get(self.cursor);
        let Some(current_byte) = current_byte else {
            return Ok(Token::new(
                TokenKind::Eof,
                Span::new(self.cursor, self.cursor),
            ));
        };

        match current_byte {
            b'.' => self.advance(TokenKind::Dot),
            b',' => self.advance(TokenKind::Comma),
            b'(' => self.advance(TokenKind::LParen),
            b')' => self.advance(TokenKind::RParen),
            b'{' => self.advance(TokenKind::LBrace),
            b'}' => self.advance(TokenKind::RBrace),
            b':' => self.advance(TokenKind::Colon),
            b'=' if bytes.get(self.cursor + 1) == Some(&b'>') => {
                self.advance_pair(TokenKind::FatArrow)
            }
            b'=' => self.with_equal(TokenKind::Eq, TokenKind::EqEq),
            b'!' => self.with_equal(TokenKind::Bang, TokenKind::BangEq),
            b'<' => self.with_equal(TokenKind::Less, TokenKind::LessEqual),
            b'>' => self.with_equal(TokenKind::Greater, TokenKind::GreaterEqual),
            b'+' => self.advance(TokenKind::Plus),
            b'-' => self.advance(TokenKind::Minus),
            b'*' => self.advance(TokenKind::Star),
            b'/' => self.advance(TokenKind::Slash),
            b'%' => self.advance(TokenKind::Percent),
            b'\r' if bytes.get(self.cursor + 1) == Some(&b'\n') => {
                self.advance_pair(TokenKind::Newline)
            }
            b'\n' | b'\r' => self.advance(TokenKind::Newline),
            b'0'..=b'9' => self.read_num(),
            b'"' => self.read_string(),
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => self.read_identifier(),
            _ => self.read_unknown(),
        }
    }

    pub fn text(&self, span: Span) -> &'a str {
        span.text(self.src)
    }
}
