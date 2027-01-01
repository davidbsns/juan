mod cursor;
mod identifier;
mod number;
mod punctuation;
mod string;
mod token;

pub use punctuation::Punctuation;
pub use token::{Token, TokenKind};

pub struct Lexer<'a> {
    src: &'a str,
    cursor: usize,
    token_start: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            src,
            cursor: 0,
            token_start: 0,
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.token_start = self.cursor;

        let bytes = self.src.as_bytes();
        let Some(byte) = bytes.get(self.cursor) else {
            return Token::new(TokenKind::Eof, 0);
        };

        match byte {
            b'\r' if bytes.get(self.cursor + 1) == Some(&b'\n') => {
                self.advance_pair(TokenKind::Newline)
            }

            b'\n' | b'\r' => self.advance(TokenKind::Newline),
            b if b.is_ascii_whitespace() => self.read_whitespace(),

            b'0'..=b'9' => self.read_num(),
            b'"' => self.read_string(),
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => self.read_identifier(),

            _ => self.read_punctuation(byte),
        }
    }
}
