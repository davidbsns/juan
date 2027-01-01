use crate::{
    Lexer,
    token::{Token, TokenKind},
};

impl Lexer<'_> {
    pub(super) fn read_string(&mut self) -> Token {
        self.cursor += 1;

        while let Some(byte) = self.src.as_bytes().get(self.cursor) {
            match byte {
                b'"' => {
                    self.cursor += 1;
                    return self.finish_token(TokenKind::Str { terminated: true });
                }

                b'\\' => self.skip_escape(),

                _ => self.cursor += 1,
            }
        }

        self.finish_token(TokenKind::Str { terminated: false })
    }

    fn skip_escape(&mut self) {
        self.cursor += 1;

        if self.cursor < self.src.len() {
            self.cursor += 1;
            self.advance_to_char_boundary();
        }
    }
}
