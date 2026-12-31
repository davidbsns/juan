use std::collections::HashMap;

use index_vec::IndexVec;
use juan_ast::{BinaryOp, Expr, ExprId, FunctionDecl, Literal, ParamDecl, Stmt, UnaryOp};
use juan_diagnostics::error::SpannedError;
use juan_span::Span;
use juan_types::{FunctionSignature, Sign, TypeId, TypeKind};

use crate::{
    Binding, LocalId, LocalInfo, SemanticFunction,
    context::{AnalysisContext, ExprContext},
    error::{SemaError, SemaResult},
};

mod type_check;

pub(crate) struct FunctionAnalyzer<'a> {
    ctx: &'a AnalysisContext<'a>,

    scopes: Vec<HashMap<&'a str, LocalId>>,
    expr_types: HashMap<ExprId, TypeId>,
    bindings: HashMap<ExprId, Binding>,
    locals: IndexVec<LocalId, LocalInfo>,
    declarations: HashMap<Span, LocalId>,
}

impl<'a> FunctionAnalyzer<'a> {
    pub fn new(ctx: &'a AnalysisContext) -> Self {
        Self {
            ctx,

            scopes: vec![HashMap::new()],
            expr_types: HashMap::new(),
            bindings: HashMap::new(),
            locals: IndexVec::new(),
            declarations: HashMap::new(),
        }
    }

    pub fn analyze(
        &mut self,
        func: &FunctionDecl,
        signature: &FunctionSignature,
    ) -> SemaResult<()> {
        self.register_parameters(&func.params, signature)?;

        self.analyze_expr(func.body, ExprContext::Expected(signature.return_type))?;

        Ok(())
    }

    fn register_parameters(
        &mut self,
        params: &[ParamDecl],
        signature: &FunctionSignature,
    ) -> SemaResult<()> {
        for (param, &ty) in params.iter().zip(&signature.parameter_types) {
            self.declare_local(
                param.name,
                param.ty.name,
                ty,
                SemaError::DuplicateParameterName,
            )?;
        }

        Ok(())
    }

    fn analyze_expr(&mut self, id: ExprId, context: ExprContext) -> SemaResult<TypeId> {
        let node = &self.ctx.ast[id];

        let ty = match &node.expr {
            Expr::Literal(literal) => match literal {
                Literal::Int(value) => {
                    self.integer_literal(*value, Sign::Positive, context, node.span)?
                }
                Literal::Bool(_) => self.ctx.primitives.bool,
            },

            Expr::BinaryOp { left, right, op } => {
                let expected = match op {
                    BinaryOp::Add
                    | BinaryOp::Sub
                    | BinaryOp::Mul
                    | BinaryOp::Div
                    | BinaryOp::Rem => self.expected_integer(context),
                    _ => None,
                };

                let hint = expected.or_else(|| self.integer_hint(*right));
                let lhs = self.analyze_expr(
                    *left,
                    hint.map_or(ExprContext::Value, ExprContext::Expected),
                )?;

                self.analyze_expr(*right, ExprContext::Expected(lhs))?;

                self.check_binary_op(*op, lhs, node.span)?
            }

            Expr::UnaryOp { operand, op } => {
                let ty = match (op, &self.ctx.ast[*operand].expr) {
                    (UnaryOp::Neg, Expr::Literal(Literal::Int(value))) => {
                        let ty =
                            self.integer_literal(*value, Sign::Negative, context, node.span)?;

                        self.expr_types.insert(*operand, ty);

                        ty
                    }

                    (UnaryOp::Neg, _) => {
                        let hint = self.expected_integer(context);
                        self.analyze_expr(
                            *operand,
                            hint.map_or(ExprContext::Value, ExprContext::Expected),
                        )?
                    }

                    (UnaryOp::Not, _) => self.analyze_expr(*operand, ExprContext::Value)?,
                };
                self.check_unary_op(*op, ty, node.span)?
            }

            Expr::Block { statements, tail } => {
                self.scopes.push(HashMap::new());

                for stmt in statements {
                    match stmt {
                        Stmt::ExprStmt(id) => {
                            self.analyze_expr(*id, ExprContext::Discard)?;
                        }

                        Stmt::VariableDecl {
                            name,
                            value,
                            var_type,
                            ..
                        } => {
                            let expected =
                                self.ctx.resolver.resolve_type(var_type, self.ctx.src)?;

                            self.analyze_expr(*value, ExprContext::Expected(expected))?;

                            self.declare_local(
                                *name,
                                var_type.name,
                                expected,
                                SemaError::DuplicateVariableName,
                            )?;
                        }
                    }
                }

                let type_id = match tail {
                    Some(tail) => self.analyze_expr(*tail, context)?,
                    None => self.ctx.primitives.unit,
                };
                self.scopes.pop();

                type_id
            }

            Expr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.analyze_expr(*condition, ExprContext::Expected(self.ctx.primitives.bool))?;

                match (context, else_branch) {
                    (ExprContext::Discard, _) => {
                        self.analyze_expr(*then_branch, ExprContext::Discard)?;
                        if let Some(branch) = else_branch {
                            self.analyze_expr(*branch, ExprContext::Discard)?;
                        }
                        self.ctx.primitives.unit
                    }

                    (ExprContext::Expected(ty), None) if ty == self.ctx.primitives.unit => {
                        self.analyze_expr(*then_branch, context)?;
                        ty
                    }

                    (_, None) => {
                        return Err(SpannedError {
                            kind: SemaError::MissingElse,
                            span: node.span,
                        });
                    }

                    (_, Some(branch)) => {
                        let then_context = match context {
                            ExprContext::Value => self
                                .integer_hint(*branch)
                                .map_or(context, ExprContext::Expected),
                            _ => context,
                        };

                        let ty = self.analyze_expr(*then_branch, then_context)?;
                        self.analyze_expr(*branch, ExprContext::Expected(ty))?;

                        ty
                    }
                }
            }

            Expr::Identifier => {
                let ident_name = node.span.text(self.ctx.src);

                let local = self
                    .scopes
                    .iter()
                    .rev()
                    .find_map(|scope| scope.get(ident_name))
                    .copied()
                    .ok_or_else(|| SpannedError {
                        kind: SemaError::UndefinedVariable(ident_name.to_string()),
                        span: node.span,
                    })?;

                let binding = Binding::Local(local);

                self.bindings.insert(id, binding);

                self.locals[local].type_id
            }

            Expr::Call { callee, args } => {
                let node = &self.ctx.ast[*callee];
                if !matches!(node.expr, Expr::Identifier) {
                    return Err(SpannedError {
                        kind: SemaError::InvalidCallee,
                        span: node.span,
                    });
                }

                let func_name = node.span.text(self.ctx.src);
                let func_id = self.ctx.functions.get(func_name);

                let Some(func_id) = func_id else {
                    return Err(SpannedError {
                        kind: SemaError::UnknownFunction(func_name.to_owned()),
                        span: node.span,
                    });
                };

                let func = self.ctx.signatures.get(*func_id);

                let Some(func) = func else {
                    return Err(SpannedError {
                        kind: SemaError::UnknownFunction(func_name.to_owned()),
                        span: node.span,
                    });
                };

                if args.len() != func.parameter_types.len() {
                    return Err(SpannedError {
                        kind: SemaError::ArgumentCountMismatch {
                            name: func_name.to_owned(),
                            expected: func.parameter_types.len() as u32,
                            actual: args.len() as u32,
                        },
                        span: node.span,
                    });
                }

                for (&arg, &expected) in args.iter().zip(&func.parameter_types) {
                    self.analyze_expr(arg, ExprContext::Expected(expected))?;
                }

                self.bindings.insert(*callee, Binding::Function(*func_id));

                func.return_type
            }

            Expr::Group { inner } => self.analyze_expr(*inner, context)?,
        };

        if let ExprContext::Expected(expected) = context {
            self.check_type(expected, ty, node.span)?;
        }

        self.expr_types.insert(id, ty);
        Ok(ty)
    }

    fn expected_integer(&self, context: ExprContext) -> Option<TypeId> {
        match context {
            ExprContext::Expected(id) if self.ctx.types.get(id).is_integer() => Some(id),
            _ => None,
        }
    }

    fn integer_hint(&self, id: ExprId) -> Option<TypeId> {
        let node = &self.ctx.ast[id];
        let ty = match &node.expr {
            Expr::Identifier => {
                let name = node.span.text(self.ctx.src);
                let local = self.scopes.iter().rev().find_map(|scope| scope.get(name))?;
                self.locals[*local].type_id
            }

            Expr::Call { callee, .. } => {
                let name = self.ctx.ast[*callee].span.text(self.ctx.src);
                let function = self.ctx.functions.get(name)?;
                self.ctx.signatures[*function].return_type
            }

            Expr::UnaryOp {
                op: UnaryOp::Neg,
                operand,
            } => return self.integer_hint(*operand),

            Expr::BinaryOp {
                op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem,
                left,
                right,
            } => {
                return self
                    .integer_hint(*left)
                    .or_else(|| self.integer_hint(*right));
            }

            Expr::Block {
                statements,
                tail: Some(tail),
            } if statements.is_empty() => return self.integer_hint(*tail),

            _ => return None,
        };

        self.ctx.types.get(ty).is_integer().then_some(ty)
    }

    fn integer_literal(
        &self,
        value: u128,
        sign: Sign,
        context: ExprContext,
        span: Span,
    ) -> SemaResult<TypeId> {
        let id = self
            .expected_integer(context)
            .unwrap_or(self.ctx.primitives.i32);

        let kind = *self.ctx.types.get(id);
        let TypeKind::Int(int) = kind else {
            unreachable!()
        };

        if sign == Sign::Negative && !kind.is_signed_integer() {
            return Err(SpannedError {
                kind: SemaError::InvalidUnaryOperator {
                    op: UnaryOp::Neg,
                    ty: kind,
                },
                span,
            });
        }

        if !int.fits_literal(value, sign) {
            return Err(SpannedError {
                kind: SemaError::IntegerOutOfRange { ty: kind },
                span,
            });
        }

        Ok(id)
    }

    fn declare_local(
        &mut self,
        name: Span,
        type_span: Span,
        type_id: TypeId,
        duplicate: fn(String) -> SemaError,
    ) -> SemaResult<LocalId> {
        let ident = name.text(self.ctx.src);
        let scope = self.scopes.last_mut().unwrap();

        if scope.contains_key(ident) {
            return Err(SpannedError {
                kind: duplicate(ident.to_owned()),
                span: name,
            });
        }

        let id = self.locals.push(LocalInfo {
            name,
            type_span,
            type_id,
        });

        self.declarations.insert(name, id);
        scope.insert(ident, id);

        Ok(id)
    }

    pub fn finish(self, signature: FunctionSignature) -> SemanticFunction {
        SemanticFunction {
            signature,
            expr_types: self.expr_types,
            bindings: self.bindings,
            locals: self.locals,
            declarations: self.declarations,
        }
    }
}
