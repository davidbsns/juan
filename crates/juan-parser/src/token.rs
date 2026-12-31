use juan_ast::Literal;
use juan_lexer::tokens::{Token, TokenKind};
use juan_span::Span;

use crate::{ParseResult, Parser, error::ParserError};

impl Parser<'_> {
    pub(super) fn advance(&mut self) -> ParseResult<()> {
        self.current_token = self
            .lexer
            .next_token()
            .map_err(|err| err.map(ParserError::Lexer))?;

        Ok(())
    }

    pub(super) fn expect(&mut self, kind: TokenKind) -> ParseResult<Token> {
        let token = self.current_token.clone();
        if token.kind != kind {
            return Err(self.error(ParserError::ExpectedToken {
                expected: kind,
                found: token.kind,
            }));
        };

        self.advance()?;

        Ok(token)
    }

    pub(super) fn check_delimiter(&self, opening: Span, expected: TokenKind) -> ParseResult<()> {
        let found = self.current_token.kind;
        if found != expected
            && matches!(
                found,
                TokenKind::Eof | TokenKind::RBrace | TokenKind::RParen
            )
        {
            return Err(self.error(ParserError::UnclosedDelimiter { opening, expected }));
        }
        Ok(())
    }

    pub(super) fn skip_newlines(&mut self) -> ParseResult<()> {
        while self.current_token.kind == TokenKind::Newline {
            self.advance()?;
        }

        Ok(())
    }

    pub(super) fn eat(&mut self, kind: TokenKind) -> ParseResult<bool> {
        if self.current_token.kind != kind {
            return Ok(false);
        }

        self.advance()?;
        Ok(true)
    }

    #[inline]
    fn current_bytes(&self) -> &[u8] {
        &self.lexer.src[self.current_token.span.range()]
    }

    #[inline]
    fn current_str(&self) -> ParseResult<&str> {
        std::str::from_utf8(self.current_bytes()).map_err(|_| self.error(ParserError::InvalidUtf8))
    }

    pub(super) fn parse_literal_token(&self) -> ParseResult<Option<Literal>> {
        let lit = match self.current_token.kind {
            TokenKind::Int => {
                let s = self.current_str()?;
                let value: u128 = s
                    .parse()
                    .map_err(|_| self.error(ParserError::IntegerLiteralOverflow))?;

                Literal::Int(value)
            }
            TokenKind::True => Literal::Bool(true),
            TokenKind::False => Literal::Bool(false),

            _ => return Ok(None),
        };

        Ok(Some(lit))
    }
}
