use juan_diagnostics::error::SpannedError;
use juan_span::Span;

use crate::{
    Lexer, LexerResult,
    error::LexerError,
    tokens::{Token, TokenKind},
};

impl Lexer<'_> {
    pub(super) fn read_string(&mut self) -> LexerResult<Token> {
        let start = self.cursor;
        self.cursor += 1;

        while let Some(byte) = self.src.as_bytes().get(self.cursor) {
            match byte {
                b'"' => {
                    self.cursor += 1;

                    return Ok(Token::new(TokenKind::Str, Span::new(start, self.cursor)));
                }

                b'\\' => self.read_escape()?,

                _ => self.cursor += 1,
            }
        }

        Err(SpannedError {
            kind: LexerError::UnterminatedString,
            span: Span::new(start, start + 1),
        })
    }

    fn read_escape(&mut self) -> LexerResult<()> {
        let start = self.cursor;
        self.cursor += 1;

        let Some(&byte) = self.src.as_bytes().get(self.cursor) else {
            return Err(self.invalid_escape(start));
        };

        self.cursor += 1;

        match byte {
            b'n' | b'r' | b't' | b'\\' | b'"' => Ok(()),
            b'u' => self.read_unicode_escape(start),
            _ => {
                self.advance_to_char_boundary();
                Err(self.invalid_escape(start))
            }
        }
    }

    fn read_unicode_escape(&mut self, start: usize) -> LexerResult<()> {
        let bytes = self.src.as_bytes();

        if bytes.get(self.cursor) != Some(&b'{') {
            return Err(self.invalid_escape(start));
        }

        self.cursor += 1;
        let digits_start = self.cursor;

        while bytes.get(self.cursor).is_some_and(u8::is_ascii_hexdigit) {
            self.cursor += 1;
        }

        let digits = &self.src[digits_start..self.cursor];

        if bytes.get(self.cursor) != Some(&b'}') {
            return Err(self.invalid_escape(start));
        }

        self.cursor += 1;

        if !(1..=6).contains(&digits.len()) {
            return Err(self.invalid_escape(start));
        }

        let value = u32::from_str_radix(digits, 16).map_err(|_| self.invalid_escape(start))?;

        if char::from_u32(value).is_none() {
            return Err(self.invalid_escape(start));
        }

        Ok(())
    }

    fn invalid_escape(&self, start: usize) -> SpannedError<LexerError> {
        SpannedError {
            kind: LexerError::InvalidEscapeSequence,
            span: Span::new(start, self.cursor),
        }
    }
}
