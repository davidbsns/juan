use juan_diagnostics::error::SpannedError;
use juan_span::Span;

use crate::{
    Lexer, LexerResult,
    error::LexerError,
    tokens::{Token, TokenKind},
};

impl Lexer<'_> {
    pub(super) fn read_unknown(&mut self) -> LexerResult<Token> {
        let start = self.cursor;
        self.cursor += 1;
        self.advance_to_char_boundary();

        Err(SpannedError {
            kind: LexerError::InvalidCharacter,
            span: Span::new(start, self.cursor),
        })
    }

    pub(super) fn with_equal(&mut self, single: TokenKind, pair: TokenKind) -> LexerResult<Token> {
        if self.src.as_bytes().get(self.cursor + 1) == Some(&b'=') {
            self.advance_pair(pair)
        } else {
            self.advance(single)
        }
    }

    pub(super) fn advance_to_char_boundary(&mut self) {
        while !self.src.is_char_boundary(self.cursor) {
            self.cursor += 1;
        }
    }

    pub(super) fn advance_pair(&mut self, kind: TokenKind) -> LexerResult<Token> {
        let start = self.cursor;
        self.cursor += 2;
        Ok(Token::new(kind, Span::new(start, self.cursor)))
    }

    pub(super) fn advance(&mut self, kind: TokenKind) -> LexerResult<Token> {
        let start = self.cursor;
        self.cursor += 1;

        Ok(Token::new(kind, Span::new(start, self.cursor)))
    }

    pub(super) fn skip_whitespace(&mut self) {
        while let Some(byte) = self.src.as_bytes().get(self.cursor) {
            if byte.is_ascii_whitespace() && !matches!(byte, b'\n' | b'\r') {
                self.cursor += 1;
            } else {
                break;
            }
        }
    }
}
