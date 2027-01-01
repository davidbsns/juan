use juan_span::Span;

use crate::{
    Lexer, LexerResult,
    tokens::{Token, TokenKind},
};

impl Lexer<'_> {
    pub(super) fn read_num(&mut self) -> LexerResult<Token> {
        let start = self.cursor;

        self.read_digits();

        let kind = if self.read_fraction() {
            TokenKind::Float
        } else {
            TokenKind::Int
        };

        Ok(Token::new(kind, Span::new(start, self.cursor)))
    }

    fn read_digits(&mut self) {
        let bytes = self.src.as_bytes();

        while bytes.get(self.cursor).is_some_and(u8::is_ascii_digit) {
            self.cursor += 1;
        }
    }

    fn read_fraction(&mut self) -> bool {
        let bytes = self.src.as_bytes();

        if bytes.get(self.cursor) != Some(&b'.')
            || !bytes.get(self.cursor + 1).is_some_and(u8::is_ascii_digit)
        {
            return false;
        }

        self.cursor += 1;
        self.read_digits();

        true
    }
}
