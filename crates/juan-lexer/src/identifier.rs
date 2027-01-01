use juan_span::Span;

use crate::{
    Lexer, LexerResult,
    tokens::{KEYWORDS, Token, TokenKind},
};

impl Lexer<'_> {
    pub(super) fn read_identifier(&mut self) -> LexerResult<Token> {
        let start = self.cursor;
        let mut end = self.cursor;
        let bytes = self.src.as_bytes();
        while end < bytes.len() {
            let byte = bytes[end];
            if !byte.is_ascii_alphanumeric() && byte != b'_' {
                break;
            }

            end += 1;
        }

        let ident = bytes.get(start..end);
        let Some(ident) = ident else {
            return Ok(Token::new(TokenKind::Eof, Span::new(start, end)));
        };

        self.cursor = end;

        if let Some(kind) = KEYWORDS.get(ident) {
            Ok(Token::new(*kind, Span::new(start, end)))
        } else {
            Ok(Token::new(TokenKind::Identifier, Span::new(start, end)))
        }
    }
}
