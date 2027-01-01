use juan_ast::{ParsedModule, SyntaxTree};
use juan_diagnostics::error::SpannedError;
use juan_lexer::{
    Lexer,
    tokens::{Token, TokenKind},
};
use juan_span::Interner;

use crate::error::ParserError;

mod decl;
pub mod error;
mod expr;
mod op;
mod stmt;
mod token;
mod ty;

type ParseResult<T> = Result<T, SpannedError<ParserError>>;

pub struct Parser<'a> {
    lexer: &'a mut Lexer<'a>,
    interner: &'a mut Interner,
    current_token: Token,
    tree: SyntaxTree,
    in_parens: bool,
}

impl<'a> Parser<'a> {
    pub fn new(lexer: &'a mut Lexer<'a>, interner: &'a mut Interner) -> ParseResult<Self> {
        let current_token = lexer
            .next_token()
            .map_err(|err| err.map(ParserError::Lexer))?;

        Ok(Self {
            lexer,
            interner,
            current_token,
            tree: SyntaxTree::new(),
            in_parens: false,
        })
    }

    pub fn parse(mut self) -> ParseResult<ParsedModule> {
        self.skip_newlines()?;
        let decl = self.parse_module()?;

        // TODO: make .expect handle clean ergonomics with slices
        if matches!(self.current_token.kind, TokenKind::Newline | TokenKind::Eof) {
            self.advance()?;
        } else {
            return Err(self.error(ParserError::ExpectedOneOf {
                expected: vec![TokenKind::Newline, TokenKind::Eof],
                found: self.current_token.kind,
            }));
        }

        let mut functions = vec![];

        loop {
            match self.current_token.kind {
                TokenKind::Fn => {
                    let decl = self.parse_function()?;
                    functions.push(decl);
                }

                TokenKind::Newline => self.advance()?,

                TokenKind::Eof => break,

                found => return Err(self.error(ParserError::ExpectedDeclaration { found })),
            }
        }

        Ok(ParsedModule {
            decl,
            tree: self.tree,
            functions,
        })
    }

    fn error(&self, kind: ParserError) -> SpannedError<ParserError> {
        SpannedError {
            kind,
            span: self.current_token.span,
        }
    }
}
