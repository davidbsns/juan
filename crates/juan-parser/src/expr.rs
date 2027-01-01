use juan_ast::{BinaryOp, Expr, ExprId, ExprNode, Precedence, UnaryOp};
use juan_diagnostics::error::SpannedError;
use juan_lexer::tokens::TokenKind;
use juan_span::Span;

use crate::{ParseResult, Parser, error::ParserError};

impl Parser<'_> {
    pub(super) fn parse_expr(&mut self, in_parens: bool) -> ParseResult<ExprId> {
        let previous = self.in_parens;
        self.in_parens = in_parens;

        let result = self.parse_binary(None);

        self.in_parens = previous;
        result
    }

    fn parse_binary(&mut self, min: Option<Precedence>) -> ParseResult<ExprId> {
        let mut left = self.parse_unary()?;
        let mut comparison = None;

        while let Some(op) = self.current_binary_op() {
            let precedence = op.precedence();

            if min.is_some_and(|min| precedence <= min) {
                break;
            }

            if precedence == Precedence::Comparison {
                if let Some(previous) = comparison {
                    return Err(SpannedError {
                        kind: ParserError::ChainedComparison { previous },
                        span: self.current_token.span,
                    });
                }

                comparison = Some(self.current_token.span);
            }

            self.advance()?;
            self.skip_newlines()?;

            let right = self.parse_binary(Some(precedence))?;
            left = self.alloc_binary(left, right, op);
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> ParseResult<ExprId> {
        let op = match self.current_token.kind {
            TokenKind::Minus => UnaryOp::Neg,
            TokenKind::Bang => UnaryOp::Not,
            _ => return self.parse_postfix(),
        };

        let start = self.current_token.span.start();
        self.advance()?;
        self.skip_newlines()?;

        let operand = self.parse_unary()?;
        let op_end = self.tree[operand].span.end();

        let node = ExprNode {
            expr: Expr::UnaryOp { op, operand },
            span: Span::new(start, op_end),
        };

        Ok(self.tree.alloc(node))
    }

    fn parse_postfix(&mut self) -> ParseResult<ExprId> {
        let mut current_expr = self.parse_primary()?;

        loop {
            if self.in_parens {
                self.skip_newlines()?;
            }

            if self.current_token.kind != TokenKind::LParen {
                return Ok(current_expr);
            }

            let args = self.parse_args()?;

            let callee_start = self.tree[current_expr].span.start();
            let paren_end = self.expect(TokenKind::RParen)?.span.end();

            current_expr = self.tree.alloc(ExprNode {
                expr: Expr::Call {
                    callee: current_expr,
                    args,
                },
                span: Span::new(callee_start, paren_end),
            })
        }
    }

    fn parse_args(&mut self) -> ParseResult<Vec<ExprId>> {
        let opening = self.expect(TokenKind::LParen)?.span;
        self.skip_newlines()?;

        let mut args = Vec::new();
        while self.current_token.kind != TokenKind::RParen {
            self.check_delimiter(opening, TokenKind::RParen)?;
            let arg = self.parse_expr(true)?;
            args.push(arg);

            self.skip_newlines()?;
            self.check_delimiter(opening, TokenKind::RParen)?;
            if self.current_token.kind != TokenKind::RParen {
                self.expect(TokenKind::Comma)?;
            }
            self.skip_newlines()?;
        }

        Ok(args)
    }

    fn parse_primary(&mut self) -> ParseResult<ExprId> {
        match self.current_token.kind {
            TokenKind::Int | TokenKind::True | TokenKind::False => {
                if let Some(literal) = self.parse_literal_token()? {
                    let span = self.current_token.span;
                    let idx = self.tree.alloc(ExprNode {
                        expr: Expr::Literal(literal),
                        span,
                    });

                    self.advance()?;
                    Ok(idx)
                } else {
                    Err(self.error(ParserError::InvalidLiteral))
                }
            }

            TokenKind::LParen => {
                let opening = self.expect(TokenKind::LParen)?.span;
                self.skip_newlines()?;

                self.check_delimiter(opening, TokenKind::RParen)?;
                let inner = self.parse_expr(true)?;
                self.check_delimiter(opening, TokenKind::RParen)?;

                let closing = self.expect(TokenKind::RParen)?.span;

                Ok(self.tree.alloc(ExprNode {
                    expr: Expr::Group { inner },
                    span: Span::new(opening.start(), closing.end()),
                }))
            }

            TokenKind::LBrace => self.parse_block(),

            TokenKind::If => self.parse_if(),

            TokenKind::Identifier => {
                let ident = self.parse_ident()?;

                let idx = self.tree.alloc(ExprNode {
                    expr: Expr::Identifier(ident.symbol),
                    span: ident.span,
                });

                Ok(idx)
            }

            found => Err(self.error(ParserError::ExpectedExpression { found })),
        }
    }

    fn parse_if(&mut self) -> ParseResult<ExprId> {
        let token = self.expect(TokenKind::If)?;

        let if_start = token.span.start();

        let condition = self.parse_expr(false)?;
        let then_branch = self.parse_block()?;

        let else_branch = if self.eat(TokenKind::Else)? {
            Some(match self.current_token.kind {
                TokenKind::If => self.parse_if()?,
                _ => self.parse_block()?,
            })
        } else {
            None
        };

        let last = else_branch.unwrap_or(then_branch);
        let end = self.tree[last].span.end();

        Ok(self.tree.alloc(ExprNode {
            expr: Expr::If {
                condition,
                then_branch,
                else_branch,
            },
            span: Span::new(if_start, end),
        }))
    }

    pub(super) fn parse_block(&mut self) -> ParseResult<ExprId> {
        let opening = self.expect(TokenKind::LBrace)?.span;

        let (statements, tail) = self.parse_block_contents(opening)?;

        let closing = self.expect(TokenKind::RBrace)?.span;

        Ok(self.tree.alloc(ExprNode {
            expr: Expr::Block { statements, tail },
            span: Span::new(opening.start(), closing.end()),
        }))
    }

    fn alloc_binary(&mut self, left: ExprId, right: ExprId, op: BinaryOp) -> ExprId {
        let start = self.tree[left].span.start();
        let end = self.tree[right].span.end();

        self.tree.alloc(ExprNode {
            expr: Expr::BinaryOp { op, left, right },
            span: Span::new(start, end),
        })
    }
}
