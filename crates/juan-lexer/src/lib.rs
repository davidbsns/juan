pub mod error;
pub mod tokens;

use juan_diagnostics::error::SpannedError;
use juan_span::Span;

use crate::error::LexerError;
use crate::tokens::KEYWORDS;
use crate::tokens::Token;
use crate::tokens::TokenKind;

pub struct Lexer<'a> {
    pub src: &'a [u8],
    cursor: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            src: input.as_bytes(),
            cursor: 0,
        }
    }

    pub fn next_token(&mut self) -> Result<Token, SpannedError<LexerError>> {
        self.skip_whitespace();

        let current_byte = self.src.get(self.cursor);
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
            b'=' if self.src.get(self.cursor + 1) == Some(&b'>') => {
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
            b'\n' => self.advance(TokenKind::Newline),
            b'\r' => {
                let start = self.cursor;
                self.cursor += 1;

                if self.src.get(self.cursor) == Some(&b'\n') {
                    self.cursor += 1;
                }

                Ok(Token::new(
                    TokenKind::Newline,
                    Span::new(start, self.cursor),
                ))
            }

            b'0'..=b'9' => self.read_num(),
            b'"' => self.read_string(),
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => self.read_identifier(),
            _ => self.read_unknown(),
        }
    }

    fn read_unknown(&mut self) -> Result<Token, SpannedError<LexerError>> {
        let start = self.cursor;
        self.cursor += 1;

        while let Some(&byte) = self.src.get(self.cursor) {
            if byte & 0b1100_0000 != 0b1000_0000 {
                break;
            }

            self.cursor += 1;
        }

        Err(SpannedError {
            kind: LexerError::InvalidCharacter,
            span: Span::new(start, self.cursor),
        })
    }

    fn with_equal(
        &mut self,
        single: TokenKind,
        pair: TokenKind,
    ) -> Result<Token, SpannedError<LexerError>> {
        if self.src.get(self.cursor + 1) == Some(&b'=') {
            self.advance_pair(pair)
        } else {
            self.advance(single)
        }
    }

    fn advance_pair(&mut self, kind: TokenKind) -> Result<Token, SpannedError<LexerError>> {
        let start = self.cursor;
        self.cursor += 2;
        Ok(Token::new(kind, Span::new(start, self.cursor)))
    }

    fn advance(&mut self, kind: TokenKind) -> Result<Token, SpannedError<LexerError>> {
        let start = self.cursor;
        self.cursor += 1;

        Ok(Token::new(kind, Span::new(start, self.cursor)))
    }

    fn skip_whitespace(&mut self) {
        while let Some(byte) = self.src.get(self.cursor) {
            if byte.is_ascii_whitespace() && !matches!(byte, b'\n' | b'\r') {
                self.cursor += 1;
            } else {
                break;
            }
        }
    }

    fn read_string(&mut self) -> Result<Token, SpannedError<LexerError>> {
        let start = self.cursor;
        let mut end = self.cursor + 1;
        while end < self.src.len() && self.src[end] != b'"' {
            end += 1;
        }

        if end < self.src.len() {
            self.cursor = end + 1;
            Ok(Token::new(TokenKind::Str, Span::new(start, end + 1)))
        } else {
            self.cursor = self.src.len();
            Err(SpannedError {
                kind: LexerError::UnterminatedString,
                span: Span::new(start, start + 1),
            })
        }
    }

    fn read_num(&mut self) -> Result<Token, SpannedError<LexerError>> {
        let start = self.cursor;
        let mut end = start;
        let mut is_float = false;

        while end < self.src.len() && self.src[end].is_ascii_digit() {
            end += 1;
        }

        if end < self.src.len() && self.src[end] == b'.' {
            let next_byte = self.src.get(end + 1).copied();
            let is_next_digit = next_byte.map_or(false, |b| b.is_ascii_digit());

            if is_next_digit {
                is_float = true;
                end += 1;

                while end < self.src.len() && self.src[end].is_ascii_digit() {
                    end += 1;
                }
            }
        }

        self.cursor = end;

        let kind = if is_float {
            TokenKind::Float
        } else {
            TokenKind::Int
        };

        Ok(Token::new(kind, Span::new(start, end)))
    }

    fn read_identifier(&mut self) -> Result<Token, SpannedError<LexerError>> {
        let start = self.cursor;
        let mut end = self.cursor;
        while end < self.src.len() {
            let byte = self.src[end];
            if !byte.is_ascii_alphanumeric() && byte != b'_' {
                break;
            }

            end += 1;
        }

        let ident = self.src.get(start..end);
        let Some(ident) = ident else {
            return Ok(Token::new(TokenKind::Eof, Span::new(start, end)));
        };

        self.cursor = end;

        if let Some(kind) = KEYWORDS.get(ident) {
            Ok(Token::new(kind.clone(), Span::new(start, end)))
        } else {
            Ok(Token::new(TokenKind::Identifier, Span::new(start, end)))
        }
    }
}
