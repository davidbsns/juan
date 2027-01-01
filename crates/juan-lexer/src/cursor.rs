use crate::{
    Lexer,
    token::{Token, TokenKind},
};

impl Lexer<'_> {
    pub(super) fn read_unknown(&mut self) -> Token {
        self.cursor += 1;
        self.advance_to_char_boundary();

        self.finish_token(TokenKind::Unknown)
    }

    pub(super) fn advance_to_char_boundary(&mut self) {
        self.cursor = self.src.ceil_char_boundary(self.cursor);
    }

    pub(super) fn advance_pair(&mut self, kind: TokenKind) -> Token {
        self.cursor += 2;
        self.finish_token(kind)
    }

    pub(super) fn advance(&mut self, kind: TokenKind) -> Token {
        self.cursor += 1;
        self.finish_token(kind)
    }

    pub(super) fn read_whitespace(&mut self) -> Token {
        while let Some(byte) = self.src.as_bytes().get(self.cursor) {
            if byte.is_ascii_whitespace() && !matches!(byte, b'\n' | b'\r') {
                self.cursor += 1;
            } else {
                break;
            }
        }

        self.finish_token(TokenKind::Whitespace)
    }

    pub(super) fn finish_token(&self, kind: TokenKind) -> Token {
        debug_assert!(self.cursor > self.token_start);

        Token::new(kind, (self.cursor - self.token_start) as u32)
    }
}
