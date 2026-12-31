use std::collections::HashMap;

use index_vec::IndexVec;
use juan_ast::{BinaryOp, Expr, ExprId, FunctionDecl, Literal, ParamDecl, Stmt, UnaryOp};
use juan_diagnostics::error::SpannedError;
use juan_span::Span;
use juan_types::FunctionSignature;

use crate::{
    Binding, LocalId,
    context::{AnalysisContext, ExprContext},
    error::{SemaError, SemaResult},
    inference::{InferType, InferenceContext},
};

mod type_check;
mod writeback;

struct InferLocal {
    name: Span,
    type_span: Option<Span>,
    ty: InferType,
}

pub(crate) struct FunctionAnalyzer<'a> {
    ctx: &'a AnalysisContext<'a>,
    inference: InferenceContext<'a>,

    scopes: Vec<HashMap<&'a str, LocalId>>,
    expr_types: HashMap<ExprId, InferType>,
    bindings: HashMap<ExprId, Binding>,
    locals: IndexVec<LocalId, InferLocal>,
    declarations: HashMap<Span, LocalId>,
}

impl<'a> FunctionAnalyzer<'a> {
    pub fn new(ctx: &'a AnalysisContext) -> Self {
        Self {
            ctx,
            inference: InferenceContext::new(ctx.types, ctx.primitives),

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

        self.analyze_expr(
            func.body,
            ExprContext::Expected(InferType::Known(signature.return_type)),
        )?;

        Ok(())
    }

    fn register_parameters(
        &mut self,
        params: &[ParamDecl],
        signature: &FunctionSignature,
    ) -> SemaResult<()> {
        for (param, &ty) in params.iter().zip(&signature.parameter_types) {
            let ty = InferType::Known(ty);

            self.declare_local(
                param.name,
                Some(param.ty.name),
                ty,
                SemaError::DuplicateParameterName,
            )?;
        }

        Ok(())
    }

    fn analyze_expr(&mut self, id: ExprId, context: ExprContext) -> SemaResult<InferType> {
        let node = &self.ctx.ast[id];

        let ty = match &node.expr {
            Expr::Literal(literal) => self.analyze_literal(literal),

            Expr::BinaryOp { left, right, op } => {
                let lhs = self.analyze_expr(*left, ExprContext::Value)?;
                let rhs = self.analyze_expr(*right, ExprContext::Value)?;

                self.unify(lhs, rhs, self.ctx.ast[*right].span)?;

                match op {
                    BinaryOp::Add
                    | BinaryOp::Sub
                    | BinaryOp::Mul
                    | BinaryOp::Div
                    | BinaryOp::Rem => lhs,

                    BinaryOp::Eq
                    | BinaryOp::Ne
                    | BinaryOp::Gt
                    | BinaryOp::Ge
                    | BinaryOp::Lt
                    | BinaryOp::Le => InferType::Known(self.ctx.primitives.bool),
                }
            }

            Expr::UnaryOp { operand, op } => {
                let ty = self.analyze_expr(*operand, ExprContext::Value)?;

                match op {
                    UnaryOp::Neg => ty,
                    UnaryOp::Not => {
                        let boolean = InferType::Known(self.ctx.primitives.bool);
                        self.unify(boolean, ty, self.ctx.ast[*operand].span)?;
                        boolean
                    }
                }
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
                            let (ty, type_span) = match var_type {
                                Some(ty) => {
                                    let expected = InferType::Known(
                                        self.ctx.resolver.resolve_type(ty, self.ctx.src)?,
                                    );

                                    (
                                        self.analyze_expr(*value, ExprContext::Expected(expected))?,
                                        Some(ty.name),
                                    )
                                }

                                None => (self.analyze_expr(*value, ExprContext::Value)?, None),
                            };

                            self.declare_local(
                                *name,
                                type_span,
                                ty,
                                SemaError::DuplicateVariableName,
                            )?;
                        }
                    }
                }

                let type_id = match tail {
                    Some(tail) => self.analyze_expr(*tail, context)?,
                    None => InferType::Known(self.ctx.primitives.unit),
                };
                self.scopes.pop();

                type_id
            }

            Expr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.analyze_expr(
                    *condition,
                    ExprContext::Expected(InferType::Known(self.ctx.primitives.bool)),
                )?;

                match (context, else_branch) {
                    (ExprContext::Discard, _) => {
                        self.analyze_expr(*then_branch, ExprContext::Discard)?;
                        if let Some(branch) = else_branch {
                            self.analyze_expr(*branch, ExprContext::Discard)?;
                        }
                        InferType::Known(self.ctx.primitives.unit)
                    }

                    (ExprContext::Expected(ty), None)
                        if ty == InferType::Known(self.ctx.primitives.unit) =>
                    {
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
                        let ty = self.analyze_expr(*then_branch, context)?;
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

                self.locals[local].ty
            }

            Expr::Call { callee, args } => {
                let node = &self.ctx.ast[self.ctx.ast.ungroup(*callee)];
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
                    self.analyze_expr(arg, ExprContext::Expected(InferType::Known(expected)))?;
                }

                self.bindings.insert(*callee, Binding::Function(*func_id));

                InferType::Known(func.return_type)
            }

            Expr::Group { inner } => self.analyze_expr(*inner, context)?,
        };

        if let ExprContext::Expected(expected) = context {
            self.unify(expected, ty, node.span)?;
        }

        self.expr_types.insert(id, ty);
        Ok(ty)
    }

    /*fn integer_literal(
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
    }*/

    fn analyze_literal(&mut self, literal: &Literal) -> InferType {
        match literal {
            Literal::Int(_) => self.inference.fresh_integer(),
            Literal::Bool(_) => InferType::Known(self.ctx.primitives.bool),
        }
    }

    fn declare_local(
        &mut self,
        name: Span,
        type_span: Option<Span>,
        ty: InferType,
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

        let id = self.locals.push(InferLocal {
            name,
            type_span,
            ty,
        });

        self.declarations.insert(name, id);
        scope.insert(ident, id);

        Ok(id)
    }
}
