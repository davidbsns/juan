use juan_ast::{ExprId, Stmt};
use juan_lexer::tokens::TokenKind;
use juan_span::Span;

use crate::{ParseResult, Parser, error::ParserError};

impl Parser<'_> {
    fn parse_var(&mut self) -> ParseResult<Stmt> {
        // This function should also be used for const
        let let_token = self.expect(TokenKind::Let)?;
        let var_token = self.expect(TokenKind::Identifier)?;

        let var_type = if self.eat(TokenKind::Colon)? {
            Some(self.parse_type()?)
        } else {
            None
        };

        self.expect(TokenKind::Eq)?;
        self.skip_newlines()?;

        if matches!(self.current_token.kind, TokenKind::Eof | TokenKind::RBrace) {
            return Err(self.error(ParserError::MissingInitializer));
        }
        let value = self.parse_expr(false)?;

        let start = let_token.span.start();
        let end = self.tree[value].span.end();

        Ok(Stmt::VariableDecl {
            name: var_token.span,
            span: Span::new(start, end),
            value,
            var_type,
        })
    }

    pub(super) fn parse_stmt(&mut self) -> ParseResult<Stmt> {
        match self.current_token.kind {
            TokenKind::Let => self.parse_var(),
            _ => Ok(Stmt::ExprStmt(self.parse_expr(false)?)),
        }
    }

    pub(super) fn parse_block_contents(
        &mut self,
        opening: Span,
    ) -> ParseResult<(Vec<Stmt>, Option<ExprId>)> {
        let mut statements = Vec::new();

        loop {
            self.skip_newlines()?;

            self.check_delimiter(opening, TokenKind::RBrace)?;

            if self.current_token.kind == TokenKind::RBrace {
                break;
            }

            statements.push(self.parse_stmt()?);

            self.check_delimiter(opening, TokenKind::RBrace)?;
            if !matches!(
                self.current_token.kind,
                TokenKind::Newline | TokenKind::RBrace
            ) {
                return Err(self.error(ParserError::ExpectedOneOf {
                    expected: vec![TokenKind::RBrace, TokenKind::Newline],
                    found: self.current_token.kind,
                }));
            }
        }

        let tail = match statements.last() {
            Some(Stmt::ExprStmt(node)) => Some(*node),
            _ => None,
        };

        if tail.is_some() {
            statements.pop();
        }

        Ok((statements, tail))
    }
}
