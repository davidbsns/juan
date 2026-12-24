use juan_ast::{
    Expr, ExprId, ExprNode, FunctionDecl, Literal, ModuleDecl, Op, ParamDecl, ParsedModule, Stmt,
    SyntaxTree, TypeRef, UnaryOp,
};
use juan_lexer::{
    Lexer,
    tokens::{Token, TokenKind},
};
use juan_span::Span;

use crate::error::ParserError;

pub mod error;

pub struct Parser<'a> {
    lexer: &'a mut Lexer<'a>,
    current_token: Token,
    tree: SyntaxTree,
    in_parens: bool,
}

impl<'a> Parser<'a> {
    pub fn new(lexer: &'a mut Lexer<'a>) -> Self {
        let current_token = lexer.next_token();

        Self {
            lexer,
            current_token,
            tree: SyntaxTree::new(),
            in_parens: false,
        }
    }

    pub fn parse(mut self) -> Result<ParsedModule, ParserError> {
        let decl = self.parse_module()?;

        // TODO: make .expect handle clean ergonomics with slices
        if matches!(self.current_token.kind, TokenKind::Newline | TokenKind::Eof) {
            self.advance();
        } else {
            return Err(ParserError::ExpectedOneOf(
                self.current_token.kind,
                vec![TokenKind::Newline, TokenKind::Eof],
            ));
        }

        let mut functions = vec![];

        loop {
            match self.current_token.kind {
                TokenKind::Fn => {
                    let decl = self.parse_function()?;
                    functions.push(decl);

                    Ok(())
                }

                TokenKind::Newline => {
                    self.advance();
                    continue;
                }

                TokenKind::Eof => break,

                _ => {
                    return Err(ParserError::UnexpectedToken(
                        self.current_token.kind.clone(),
                    ));
                }
            }?;
        }

        Ok(ParsedModule {
            decl,
            tree: self.tree,
            functions,
        })
    }

    fn advance(&mut self) {
        self.current_token = self.lexer.next_token();
    }

    fn expect(&mut self, kind: TokenKind) -> Result<Token, ParserError> {
        let token = self.current_token.clone();
        if token.kind != kind {
            return Err(ParserError::TokenMismatch(token.kind, kind));
        }

        self.advance();

        Ok(token)
    }

    fn skip_newlines(&mut self) {
        loop {
            if self.current_token.kind == TokenKind::Newline {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn parse_module(&mut self) -> Result<ModuleDecl, ParserError> {
        self.expect(TokenKind::Module)?;

        let token = self.expect(TokenKind::Identifier)?;

        let (start, len) = token.span.unpack();
        let mut end = start + len;

        while self.current_token.kind == TokenKind::Dot {
            self.advance();

            let token = self.expect(TokenKind::Identifier)?;

            let (start_offset, len_offset) = token.span.unpack::<usize>();
            end = start_offset + len_offset;
        }

        Ok(ModuleDecl {
            path_span: Span::new(start, end),
        })
    }

    fn allocate(&mut self, left: ExprId, right: ExprId, op: Op) -> ExprId {
        let (left_start, _) = self.tree[left].span.unpack();
        let (right_start, len) = self.tree[right].span.unpack::<usize>();

        self.tree.alloc(ExprNode {
            expr: Expr::BinaryOp { op, left, right },
            span: Span::new(left_start, right_start + len),
        })
    }

    fn parse_function(&mut self) -> Result<FunctionDecl, ParserError> {
        let start_token = self.expect(TokenKind::Fn)?;

        let ident_token = self.expect(TokenKind::Identifier)?;
        let (ident_start, ident_len) = ident_token.span.unpack();

        let name = Span::new(ident_start, ident_start + ident_len);

        let mut params = vec![];

        self.expect(TokenKind::LParen)?;
        self.skip_newlines();

        while self.current_token.kind == TokenKind::Identifier {
            let param_token = self.expect(TokenKind::Identifier)?;
            self.skip_newlines();

            let (start, _) = param_token.span.unpack();

            self.expect(TokenKind::Colon)?;
            self.skip_newlines();

            let type_token = self.expect(TokenKind::Identifier)?;
            self.skip_newlines();

            let (type_start, type_len) = type_token.span.unpack::<usize>();

            let param = ParamDecl {
                name: param_token.span.clone(),
                span: Span::new(start, type_start + type_len),
                ty: TypeRef {
                    name: type_token.span.clone(),
                },
            };

            params.push(param);

            if self.current_token.kind != TokenKind::RParen {
                self.skip_newlines();
                self.expect(TokenKind::Comma)?;
                self.skip_newlines();
            }
        }

        self.expect(TokenKind::RParen)?;

        let mut return_type = None;

        if self.current_token.kind == TokenKind::Colon {
            self.advance();

            let type_token = self.expect(TokenKind::Identifier)?;
            return_type = Some(TypeRef {
                name: type_token.span.clone(),
            });
        }

        // Expressional functions
        if self.current_token.kind == TokenKind::FatArrow {
            self.expect(TokenKind::FatArrow)?;

            let body = self.parse_expr(false)?;
            let (start, len) = self.tree[body].span.unpack::<usize>();

            let (token_start, _) = start_token.span.unpack();
            let span = Span::new(token_start, start + len);

            return Ok(FunctionDecl {
                name,
                span,
                body,
                return_type,
                params,
            });
        }

        let body = self.parse_block()?;
        let (block_start, block_len) = self.tree[body].span.unpack::<usize>();

        let (start, _) = start_token.span.unpack();
        let span = Span::new(start, block_start + block_len);

        Ok(FunctionDecl {
            name,
            span,
            body,
            return_type,
            params,
        })
    }

    fn parse_if(&mut self) -> Result<ExprId, ParserError> {
        let token = self.expect(TokenKind::If)?;

        let (if_start, _) = token.span.unpack();

        let condition = self.parse_expr(false)?;
        let then_branch = self.parse_block()?;

        let else_branch = if self.current_token.kind == TokenKind::Else {
            self.advance();
            Some(match self.current_token.kind {
                TokenKind::If => self.parse_if()?,
                _ => self.parse_block()?,
            })
        } else {
            None
        };

        let last = else_branch.unwrap_or(then_branch);
        let (end_start, len) = self.tree[last].span.unpack::<usize>();

        Ok(self.tree.alloc(ExprNode {
            expr: Expr::If {
                condition,
                then_branch,
                else_branch,
            },
            span: Span::new(if_start, end_start + len),
        }))
    }

    fn parse_var(&mut self) -> Result<Stmt, ParserError> {
        // This function should also be used for const
        let let_token = self.expect(TokenKind::Let)?;
        let var_token = self.expect(TokenKind::Identifier)?;
        self.expect(TokenKind::Colon)?;

        // This should be optional, but not for now
        let type_token = self.expect(TokenKind::Identifier)?;

        self.expect(TokenKind::Eq)?;

        let value = self.parse_expr(false)?;

        let (start, _) = let_token.span.unpack::<usize>();
        let (end_start, end_len) = self.tree[value].span.unpack::<usize>();

        Ok(Stmt::VariableDecl {
            name: var_token.span.clone(),
            span: Span::new(start, end_start + end_len),
            value,
            var_type: TypeRef {
                name: type_token.span.clone(),
            },
        })
    }

    fn parse_expr(&mut self, in_parens: bool) -> Result<ExprId, ParserError> {
        let previous = self.in_parens;
        self.in_parens = in_parens;
        let result = self.parse_comparison();
        self.in_parens = previous;
        result
    }

    fn parse_comparison(&mut self) -> Result<ExprId, ParserError> {
        let left = self.parse_term()?;

        let op = match self.current_token.kind {
            TokenKind::EqEq => Op::Eq,
            TokenKind::BangEq => Op::Ne,
            TokenKind::Greater => Op::Gt,
            TokenKind::GreaterEqual => Op::Ge,
            TokenKind::Less => Op::Lt,
            TokenKind::LessEqual => Op::Le,
            _ => return Ok(left),
        };

        self.advance();

        let right = self.parse_term()?;

        Ok(self.allocate(left, right, op))
    }

    fn parse_block(&mut self) -> Result<ExprId, ParserError> {
        let token = self.expect(TokenKind::LBrace)?;
        let (start, _) = token.span.unpack();

        self.skip_newlines();

        let mut statements = vec![];

        loop {
            self.skip_newlines();

            match self.current_token.kind {
                TokenKind::RBrace => break,
                TokenKind::Eof => {
                    return Err(ParserError::TokenMismatch(
                        self.current_token.kind,
                        TokenKind::RBrace,
                    ));
                }
                TokenKind::Let => statements.push(self.parse_var()?),

                _ => {
                    let node = self.parse_expr(false)?;
                    statements.push(Stmt::ExprStmt(node));
                }
            }

            if !matches!(
                self.current_token.kind,
                TokenKind::Newline | TokenKind::RBrace
            ) {
                return Err(ParserError::ExpectedOneOf(
                    self.current_token.kind,
                    vec![TokenKind::RBrace, TokenKind::Newline],
                ));
            }
        }

        let brace = self.expect(TokenKind::RBrace)?;
        let (b_start, b_len) = brace.span.unpack::<usize>();

        let tail = match statements.last() {
            Some(Stmt::ExprStmt(node)) => Some(*node),
            _ => None,
        };

        if tail.is_some() {
            statements.pop();
        }

        Ok(self.tree.alloc(ExprNode {
            expr: Expr::Block { statements, tail },
            span: Span::new(start, b_start + b_len),
        }))
    }

    fn parse_factor(&mut self) -> Result<ExprId, ParserError> {
        let mut left = self.parse_unary()?;

        loop {
            if self.in_parens {
                self.skip_newlines();
            }

            let op = match self.current_token.kind {
                TokenKind::Star => Op::Mul,
                TokenKind::Slash => Op::Div,
                TokenKind::Percent => Op::Rem,
                _ => break,
            };

            self.advance();
            self.skip_newlines();

            let right = self.parse_unary()?;
            left = self.allocate(left, right, op);
        }

        Ok(left)
    }

    fn parse_term(&mut self) -> Result<ExprId, ParserError> {
        let mut left = self.parse_factor()?;

        loop {
            if self.in_parens {
                self.skip_newlines();
            }

            let op = match self.current_token.kind {
                TokenKind::Plus => Op::Add,
                TokenKind::Minus => Op::Sub,
                _ => break,
            };

            self.advance();
            self.skip_newlines();

            let right = self.parse_factor()?;
            left = self.allocate(left, right, op);
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<ExprId, ParserError> {
        let op = match self.current_token.kind {
            TokenKind::Minus => UnaryOp::Neg,
            TokenKind::Bang => UnaryOp::Not,
            _ => return self.parse_postfix(),
        };

        let (start, _) = self.current_token.span.unpack();
        self.advance();
        self.skip_newlines();

        let operand = self.parse_unary()?;
        let (op_start, op_len) = self.tree[operand].span.unpack::<usize>();

        let node = ExprNode {
            expr: Expr::UnaryOp { op, operand },
            span: Span::new(start, op_start + op_len),
        };

        Ok(self.tree.alloc(node))
    }

    fn parse_postfix(&mut self) -> Result<ExprId, ParserError> {
        let mut current_expr = self.parse_primary()?;

        loop {
            if self.in_parens {
                self.skip_newlines();
            }

            if self.current_token.kind != TokenKind::LParen {
                return Ok(current_expr);
            }

            self.expect(TokenKind::LParen)?;
            self.skip_newlines();

            let mut args = vec![];
            while self.current_token.kind != TokenKind::RParen {
                let arg = self.parse_expr(true)?;
                args.push(arg);

                self.skip_newlines();
                if self.current_token.kind != TokenKind::RParen {
                    self.expect(TokenKind::Comma)?;
                }
                self.skip_newlines();
            }

            self.skip_newlines();

            let (r_start, r_len) = self.expect(TokenKind::RParen)?.span.unpack::<usize>();

            let (callee_start, _) = self.tree[current_expr].span.unpack();

            current_expr = self.tree.alloc(ExprNode {
                expr: Expr::Call {
                    callee: current_expr,
                    args,
                },
                span: Span::new(callee_start, r_start + r_len),
            })
        }
    }

    fn parse_primary(&mut self) -> Result<ExprId, ParserError> {
        match self.current_token.kind {
            TokenKind::Int | TokenKind::True | TokenKind::False => {
                if let Some(literal) = self.parse_literal_token()? {
                    let span = self.current_token.span;
                    let idx = self.tree.alloc(ExprNode {
                        expr: Expr::Literal(literal),
                        span,
                    });

                    self.advance();
                    return Ok(idx);
                } else {
                    return Err(ParserError::InvalidLiteralToken);
                }
            }

            TokenKind::LParen => {
                self.advance();
                self.skip_newlines();

                let idx = self.parse_expr(true)?;
                self.expect(TokenKind::RParen)?;

                Ok(idx)
            }

            TokenKind::LBrace => {
                let idx = self.parse_block()?;

                Ok(idx)
            }

            TokenKind::If => {
                let idx = self.parse_if()?;

                Ok(idx)
            }

            TokenKind::Identifier => {
                // TODO: might delegate this into a parse_identifier function for consistency
                let (ident_start, ident_len) =
                    self.expect(TokenKind::Identifier)?.span.unpack::<usize>();

                let idx = self.tree.alloc(ExprNode {
                    expr: Expr::Identifier,
                    span: Span::new(ident_start, ident_start + ident_len),
                });

                Ok(idx)
            }

            _ => Err(ParserError::UnexpectedToken(
                self.current_token.kind.clone(),
            )),
        }
    }

    #[inline]
    fn current_bytes(&self) -> &[u8] {
        let (start, len) = self.current_token.span.unpack();
        &self.lexer.src[start..start + len]
    }

    #[inline]
    fn current_str(&self) -> Result<&str, ParserError> {
        std::str::from_utf8(self.current_bytes()).map_err(|_| ParserError::InvalidUtf8)
    }

    fn parse_literal_token(&self) -> Result<Option<Literal>, ParserError> {
        let lit = match self.current_token.kind {
            TokenKind::Int => {
                let s = self.current_str()?;
                let value: i64 = s.parse().map_err(|_| ParserError::IntOverflow)?;
                Literal::Int(value)
            }
            TokenKind::True => Literal::Bool(true),
            TokenKind::False => Literal::Bool(false),

            _ => return Ok(None),
        };

        Ok(Some(lit))
    }
}
