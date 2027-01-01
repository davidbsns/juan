use juan_ast::{ParsedModule, SyntaxTree};
use juan_diagnostics::error::SpannedError;
use juan_span::Interner;

use crate::{
    error::ParserError,
    lexer::{Keywords, Lexer, token::Token},
    token::exp,
};

mod decl;
pub mod error;
mod expr;
mod lexer;
mod literal;
mod op;
mod stmt;
mod token;
mod ty;

type ParseResult<T> = Result<T, SpannedError<ParserError>>;

pub struct Parser<'src, 'i> {
    lexer: Lexer<'src, 'i>,
    keywords: Keywords,
    current_token: Token,
    tree: SyntaxTree,
    in_parens: bool,
}

impl<'src, 'i> Parser<'src, 'i> {
    pub fn new(src: &'src str, interner: &'i mut Interner) -> ParseResult<Self> {
        let keywords = Keywords::new(interner);
        let mut lexer = Lexer::new(src, interner);

        let current_token = lexer
            .next_token()
            .map_err(|err| err.map(ParserError::Lexer))?;

        Ok(Self {
            lexer,
            keywords,
            current_token,
            tree: SyntaxTree::new(),
            in_parens: false,
        })
    }

    pub fn parse(mut self) -> ParseResult<ParsedModule> {
        self.skip_newlines()?;
        let decl = self.parse_module()?;

        self.expect_one_of(&[exp!(Newline)], &[exp!(Eof)])?;

        let mut functions = vec![];

        loop {
            self.skip_newlines()?;

            if self.check(exp!(Eof)) {
                break;
            }

            functions.push(self.parse_declaration()?);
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
