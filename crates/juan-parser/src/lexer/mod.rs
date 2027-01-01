pub mod error;
mod keyword;
mod string;
pub mod token;

use juan_diagnostics::error::SpannedError;
use juan_lexer::{Lexer as RawLexer, TokenKind as RawTokenKind};
use juan_span::{Interner, Span, Symbol};

pub use keyword::{Keyword, KeywordKind, Keywords};

use self::{
    error::{LexerError, LexerResult},
    token::{LiteralKind, LiteralToken, Token, TokenKind},
};

pub struct Lexer<'src, 'i> {
    raw: RawLexer<'src>,
    src: &'src str,
    interner: &'i mut Interner,
    offset: usize,
}

impl<'src, 'i> Lexer<'src, 'i> {
    pub fn new(src: &'src str, interner: &'i mut Interner) -> Self {
        Self {
            raw: RawLexer::new(src),
            src,
            interner,
            offset: 0,
        }
    }

    pub fn next_token(&mut self) -> LexerResult<Token> {
        loop {
            let raw = self.raw.next_token();

            let start = self.offset;
            self.offset += raw.len as usize;

            let span = Span::new(start, self.offset);

            let kind = match raw.kind {
                RawTokenKind::Whitespace => continue,
                RawTokenKind::Identifier => TokenKind::Identifier(self.intern(span)),
                RawTokenKind::Int => self.literal(LiteralKind::Int, span),
                RawTokenKind::Float => self.literal(LiteralKind::Float, span),
                RawTokenKind::Str { terminated } => self.string_literal(span, terminated)?,
                RawTokenKind::Punctuation(p) => TokenKind::Punctuation(p),
                RawTokenKind::Newline => TokenKind::Newline,
                RawTokenKind::Eof => TokenKind::Eof,
                RawTokenKind::Unknown => {
                    return Err(SpannedError {
                        kind: LexerError::InvalidCharacter,
                        span,
                    });
                }
            };

            return Ok(Token { kind, span });
        }
    }

    pub(super) fn resolve(&self, symbol: Symbol) -> &str {
        self.interner.resolve(symbol)
    }

    fn intern(&mut self, span: Span) -> Symbol {
        self.interner.intern(span.text(self.src))
    }

    fn literal(&mut self, kind: LiteralKind, span: Span) -> TokenKind {
        TokenKind::Literal(LiteralToken {
            kind,
            symbol: self.intern(span),
        })
    }
}
