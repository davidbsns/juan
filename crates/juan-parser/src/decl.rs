use juan_ast::{FunctionDecl, ModuleDecl, ParamDecl, Path};
use juan_lexer::Punctuation;
use juan_span::Span;

use crate::{ParseResult, Parser, error::ParserError, token::exp};

impl Parser<'_, '_> {
    pub(super) fn parse_module(&mut self) -> ParseResult<ModuleDecl> {
        self.expect(exp!(kw Module))?;

        let mut segments = vec![self.parse_ident()?];

        while self.eat(exp!(Dot))? {
            segments.push(self.parse_ident()?);
        }

        let span = segments[0].span.to(segments.last().unwrap().span);

        Ok(ModuleDecl {
            path: Path { segments, span },
        })
    }

    pub(super) fn parse_function(&mut self) -> ParseResult<FunctionDecl> {
        let start_token = self.expect(exp!(kw Fn))?;

        let name = self.parse_ident()?;

        let params = self.parse_params()?;

        let return_type = if self.eat(exp!(Colon))? {
            Some(self.parse_type()?)
        } else {
            None
        };

        let body = if self.eat(exp!(FatArrow))? {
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

        let opening = self.expect(exp!(LParen))?.span;
        self.skip_newlines()?;

        while self.check_ident() {
            let name = self.parse_ident()?;
            self.skip_newlines()?;

            self.expect(exp!(Colon))?;
            self.skip_newlines()?;

            let ty = self.parse_type()?;
            self.skip_newlines()?;

            let param = ParamDecl {
                name,
                span: Span::new(name.span.start(), ty.name.span.end()),
                ty,
            };

            params.push(param);
            self.check_delimiter(opening, Punctuation::RParen)?;

            if !self.check(exp!(RParen)) {
                self.expect(exp!(Comma))?;
                self.skip_newlines()?;
            }
        }

        self.check_delimiter(opening, Punctuation::RParen)?;
        self.expect(exp!(RParen))?;

        Ok(params)
    }

    // TODO: make this return a Decl enum instead
    pub(super) fn parse_declaration(&mut self) -> ParseResult<FunctionDecl> {
        if self.check(exp!(kw Fn)) {
            return self.parse_function();
        }

        Err(self.error(ParserError::ExpectedDeclaration {
            found: self.found(),
        }))
    }
}
