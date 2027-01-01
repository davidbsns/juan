use crate::{
    Lexer,
    token::{Token, TokenKind},
};

impl Lexer<'_> {
    pub(super) fn read_identifier(&mut self) -> Token {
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

        if bytes.get(start..end).is_none() {
            return self.finish_token(TokenKind::Eof);
        }

        self.cursor = end;
        self.finish_token(TokenKind::Identifier)
    }
}
