use std::fmt::{self, Display, Formatter};

use juan_diagnostics::error::SpannedError;
use juan_lexer::Punctuation;
use juan_span::{Ident, Span};

use crate::{
    ParseResult, Parser,
    error::ParserError,
    lexer::{
        Keyword, KeywordKind,
        token::{Token, TokenKind},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenDescription {
    Token(TokenKind),
    Keyword(Keyword),
}

impl From<Punctuation> for TokenDescription {
    fn from(value: Punctuation) -> Self {
        Self::Token(TokenKind::Punctuation(value))
    }
}

impl Display for TokenDescription {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token(kind) => kind.fmt(f),
            Self::Keyword(kw) => write!(f, "`{}`", kw.as_str()),
        }
    }
}

impl<'src, 'i> Parser<'src, 'i> {
    pub(super) fn advance(&mut self) -> ParseResult<()> {
        self.current_token = self
            .lexer
            .next_token()
            .map_err(|err| err.map(ParserError::Lexer))?;

        Ok(())
    }

    pub(super) fn check(&self, expected: TokenDescription) -> bool {
        match expected {
            TokenDescription::Token(kind) => self.current_token.kind == kind,
            TokenDescription::Keyword(kw) => {
                self.current_token.kind == TokenKind::Identifier(self.keywords.symbol(kw))
            }
        }
    }

    pub(super) fn check_one_of(&self, expected: &[TokenDescription]) -> bool {
        expected.iter().any(|&e| self.check(e))
    }

    pub(super) fn eat(&mut self, expected: TokenDescription) -> ParseResult<bool> {
        if self.check(expected) {
            self.advance()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub(super) fn expect(&mut self, expected: TokenDescription) -> ParseResult<Token> {
        let token = self.current_token;

        if !self.eat(expected)? {
            return Err(SpannedError {
                kind: ParserError::ExpectedToken {
                    expected,
                    found: self.found(),
                },
                span: token.span,
            });
        }

        Ok(token)
    }

    pub(super) fn expect_one_of(
        &mut self,
        edible: &[TokenDescription],
        inedible: &[TokenDescription],
    ) -> ParseResult<()> {
        if self.check_one_of(edible) {
            self.advance()?;
        } else if !self.check_one_of(inedible) {
            return Err(self.error(ParserError::ExpectedOneOf {
                expected: edible.iter().chain(inedible).copied().collect(),
                found: self.found(),
            }));
        }

        Ok(())
    }

    pub(super) fn check_delimiter(&self, opening: Span, expected: Punctuation) -> ParseResult<()> {
        if !self.check(expected.into())
            && self.check_one_of(&[exp!(Eof), exp!(RBrace), exp!(RParen)])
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

    fn current_ident(&self) -> Option<Ident> {
        let token = self.current_token;
        let TokenKind::Identifier(symbol) = token.kind else {
            return None;
        };

        if let Some(keyword) = self.keywords.lookup(symbol)
            && matches!(keyword.kind(), KeywordKind::Strict | KeywordKind::Reserved)
        {
            return None;
        }

        Some(Ident::new(symbol, token.span))
    }

    pub(super) fn check_ident(&self) -> bool {
        self.current_ident().is_some()
    }

    pub(super) fn parse_ident(&mut self) -> ParseResult<Ident> {
        let ident = self.current_ident().ok_or_else(|| {
            self.error(ParserError::ExpectedIdentifier {
                found: self.found(),
            })
        })?;

        self.advance()?;
        Ok(ident)
    }

    pub(super) fn found(&self) -> TokenDescription {
        let kind = self.current_token.kind;

        if let TokenKind::Identifier(symbol) = kind
            && let Some(keyword) = self.keywords.lookup(symbol)
        {
            return TokenDescription::Keyword(keyword);
        }

        TokenDescription::Token(kind)
    }
}

macro_rules! exp {
    (kw $kw:ident) => {
        $crate::token::TokenDescription::Keyword($crate::lexer::Keyword::$kw)
    };
    (Newline) => {
        $crate::token::TokenDescription::Token($crate::lexer::token::TokenKind::Newline)
    };
    (Eof) => {
        $crate::token::TokenDescription::Token($crate::lexer::token::TokenKind::Eof)
    };
    ($punct:ident) => {
        $crate::token::TokenDescription::Token($crate::lexer::token::TokenKind::Punctuation(
            ::juan_lexer::Punctuation::$punct,
        ))
    };
}

pub(crate) use exp;
