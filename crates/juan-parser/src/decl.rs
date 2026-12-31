use juan_ast::{FunctionDecl, ModuleDecl, ParamDecl};
use juan_lexer::tokens::TokenKind;
use juan_span::Span;

use crate::{ParseResult, Parser};

impl Parser<'_> {
    pub(super) fn parse_module(&mut self) -> ParseResult<ModuleDecl> {
        self.expect(TokenKind::Module)?;

        let token = self.expect(TokenKind::Identifier)?;

        let start = token.span.start();
        let mut end = token.span.end();

        while self.current_token.kind == TokenKind::Dot {
            self.advance()?;

            let token = self.expect(TokenKind::Identifier)?;

            end = token.span.end();
        }

        Ok(ModuleDecl {
            path_span: Span::new(start, end),
        })
    }

    pub(super) fn parse_function(&mut self) -> ParseResult<FunctionDecl> {
        let start_token = self.expect(TokenKind::Fn)?;

        let ident_token = self.expect(TokenKind::Identifier)?;
        let name = ident_token.span;

        let params = self.parse_params()?;

        let return_type = if self.eat(TokenKind::Colon)? {
            Some(self.parse_type()?)
        } else {
            None
        };

        let body = if self.eat(TokenKind::FatArrow)? {
            self.skip_newlines()?;
            self.parse_expr(false)?
        } else {
            self.parse_block()?
        };

        let start = start_token.span.start();
        let end = self.tree[body].span.end();

        Ok(FunctionDecl {
            name,
            span: Span::new(start, end),
            body,
            return_type,
            params,
        })
    }

    fn parse_params(&mut self) -> ParseResult<Vec<ParamDecl>> {
        let mut params = Vec::new();

        let opening = self.expect(TokenKind::LParen)?.span;
        self.skip_newlines()?;

        while self.current_token.kind == TokenKind::Identifier {
            let param_token = self.expect(TokenKind::Identifier)?;
            self.skip_newlines()?;

            let start = param_token.span.start();

            self.expect(TokenKind::Colon)?;
            self.skip_newlines()?;

            let ty = self.parse_type()?;
            self.skip_newlines()?;

            let param = ParamDecl {
                name: param_token.span,
                span: Span::new(start, ty.name.end()),
                ty,
            };

            params.push(param);
            self.check_delimiter(opening, TokenKind::RParen)?;

            if self.current_token.kind != TokenKind::RParen {
                self.expect(TokenKind::Comma)?;
                self.skip_newlines()?;
            }
        }

        self.check_delimiter(opening, TokenKind::RParen)?;
        self.expect(TokenKind::RParen)?;

        Ok(params)
    }
}
