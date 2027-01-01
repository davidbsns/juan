use juan_diagnostics::error::SpannedError;
use juan_span::Span;

use crate::lexer::{
    Lexer,
    error::{LexerError, LexerResult},
    token::{LiteralKind, TokenKind},
};

impl Lexer<'_, '_> {
    pub(super) fn string_literal(
        &mut self,
        span: Span,
        terminated: bool,
    ) -> LexerResult<TokenKind> {
        if !terminated {
            return Err(SpannedError {
                kind: LexerError::UnterminatedString,
                span: Span::new(span.start(), span.start() + 1),
            });
        }

        self.validate_escapes(span)?;

        Ok(self.literal(LiteralKind::Str, span))
    }

    fn validate_escapes(&self, span: Span) -> LexerResult<()> {
        let bytes = self.src.as_bytes();
        let mut cursor = span.start() + 1;
        let end = span.end() - 1;

        while cursor < end {
            if bytes[cursor] == b'\\' {
                cursor = self.validate_escape(cursor, end)?;
            } else {
                cursor += 1;
            }
        }

        Ok(())
    }

    fn validate_escape(&self, mut cursor: usize, end: usize) -> LexerResult<usize> {
        let start = cursor;
        cursor += 1;

        let bytes = &self.src.as_bytes()[..end];

        let Some(&byte) = bytes.get(cursor) else {
            return Err(self.invalid_escape(start, cursor));
        };

        cursor += 1;

        match byte {
            b'n' | b'r' | b't' | b'\\' | b'"' => Ok(cursor),
            b'u' => self.validate_unicode_escape(cursor, start, end),
            _ => {
                cursor = self.src.ceil_char_boundary(cursor);
                Err(self.invalid_escape(start, cursor))
            }
        }
    }

    fn validate_unicode_escape(
        &self,
        mut cursor: usize,
        start: usize,
        end: usize,
    ) -> LexerResult<usize> {
        let bytes = &self.src.as_bytes()[..end];

        if bytes.get(cursor) != Some(&b'{') {
            let error_end = self.src.ceil_char_boundary((cursor + 1).min(end));
            return Err(self.invalid_escape(start, error_end));
        }

        cursor += 1;
        let digits_start = cursor;

        while bytes.get(cursor).is_some_and(u8::is_ascii_hexdigit) {
            cursor += 1;
        }

        let digits = &self.src[digits_start..cursor];

        if bytes.get(cursor) != Some(&b'}') {
            let error_end = self.src.ceil_char_boundary((cursor + 1).min(end));
            return Err(self.invalid_escape(start, error_end));
        }

        cursor += 1;

        if !(1..=6).contains(&digits.len()) {
            return Err(self.invalid_escape(start, cursor));
        }

        let value =
            u32::from_str_radix(digits, 16).map_err(|_| self.invalid_escape(start, cursor))?;

        if char::from_u32(value).is_none() {
            return Err(self.invalid_escape(start, cursor));
        }

        Ok(cursor)
    }

    fn invalid_escape(&self, start: usize, end: usize) -> SpannedError<LexerError> {
        SpannedError {
            kind: LexerError::InvalidEscapeSequence,
            span: Span::new(start, end),
        }
    }
}
