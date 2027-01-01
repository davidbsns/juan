use juan_ast::{FunctionDecl, ModuleDecl, ParamDecl, Path};
use juan_lexer::tokens::TokenKind;
use juan_span::Span;

use crate::{ParseResult, Parser};

impl Parser<'_> {
    pub(super) fn parse_module(&mut self) -> ParseResult<ModuleDecl> {
        self.expect(TokenKind::Module)?;

        let mut segments = vec![self.parse_ident()?];

        while self.current_token.kind == TokenKind::Dot {
            self.advance()?;
            segments.push(self.parse_ident()?);
        }

        let span = segments[0].span.to(segments.last().unwrap().span);

        Ok(ModuleDecl {
            path: Path { segments, span },
        })
    }

    pub(super) fn parse_function(&mut self) -> ParseResult<FunctionDecl> {
        let start_token = self.expect(TokenKind::Fn)?;

        let name = self.parse_ident()?;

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
            let name = self.parse_ident()?;
            self.skip_newlines()?;

            self.expect(TokenKind::Colon)?;
            self.skip_newlines()?;

            let ty = self.parse_type()?;
            self.skip_newlines()?;

            let param = ParamDecl {
                name,
                span: Span::new(name.span.start(), ty.name.span.end()),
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
