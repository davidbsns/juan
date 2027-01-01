use std::collections::HashMap;

use index_vec::IndexVec;
use juan_ast::{Expr, ExprId, Literal, Stmt, UnaryOp};
use juan_diagnostics::error::SpannedError;
use juan_span::Span;
use juan_types::{FunctionSignature, Sign, TypeId, TypeKind};

use crate::{
    LocalInfo, SemanticFunction,
    error::{SemaError, SemaResult},
    func_analyzer::FunctionAnalyzer,
    inference::InferType,
};

impl FunctionAnalyzer<'_> {
    pub(super) fn resolve_type(&mut self, ty: InferType, span: Span) -> SemaResult<TypeId> {
        self.inference.resolve(ty).ok_or(SpannedError {
            kind: SemaError::CannotInfer,
            span,
        })
    }

    fn writeback_negation(
        &mut self,
        id: ExprId,
        resolved: &mut HashMap<ExprId, TypeId>,
        span: Span,
    ) -> SemaResult<TypeId> {
        let node = &self.ctx.ast[id];

        let ty = match &node.expr {
            Expr::Group { inner } => self.writeback_negation(*inner, resolved, span)?,

            Expr::Literal(Literal::Int(value)) => {
                let ty = self.resolve_type(self.expr_types[&id], node.span)?;

                self.check_unary_op(UnaryOp::Neg, ty, span)?;

                let kind = *self.ctx.types.get(ty);
                let TypeKind::Int(int) = kind else {
                    unreachable!("integer literal must resolve to an integer")
                };

                if !int.fits_literal(*value, Sign::Negative) {
                    return Err(SpannedError {
                        kind: SemaError::IntegerOutOfRange { ty: kind },
                        span,
                    });
                }

                ty
            }

            _ => {
                let ty = self.writeback_expr(id, resolved)?;
                return self.check_unary_op(UnaryOp::Neg, ty, span);
            }
        };

        resolved.insert(id, ty);
        Ok(ty)
    }

    fn writeback_expr(
        &mut self,
        id: ExprId,
        resolved: &mut HashMap<ExprId, TypeId>,
    ) -> SemaResult<TypeId> {
        let node = &self.ctx.ast[id];
        let ty = self.resolve_type(self.expr_types[&id], node.span)?;

        match &node.expr {
            Expr::Literal(literal) => {
                let kind = *self.ctx.types.get(ty);

                match (literal, kind) {
                    (Literal::Int(value), TypeKind::Int(int)) => {
                        if !int.fits_literal(*value, Sign::Positive) {
                            return Err(SpannedError {
                                kind: SemaError::IntegerOutOfRange { ty: kind },
                                span: node.span,
                            });
                        }
                    }
                    (Literal::Bool(_), TypeKind::Bool) => {}
                    _ => unreachable!("literal type mismatch after inference"),
                }
            }

            Expr::Identifier(_) => {}

            Expr::BinaryOp { op, left, right } => {
                let lhs = self.writeback_expr(*left, resolved)?;
                self.writeback_expr(*right, resolved)?;

                self.check_binary_op(*op, lhs, node.span)?;
            }

            Expr::UnaryOp { op, operand } => match op {
                UnaryOp::Neg => {
                    self.writeback_negation(*operand, resolved, node.span)?;
                }

                UnaryOp::Not => {
                    let operand_ty = self.writeback_expr(*operand, resolved)?;
                    self.check_unary_op(*op, operand_ty, node.span)?;
                }
            },

            Expr::Block { statements, tail } => {
                for stmt in statements {
                    match stmt {
                        Stmt::ExprStmt(id) => {
                            self.writeback_expr(*id, resolved)?;
                        }

                        Stmt::VariableDecl { value, .. } => {
                            self.writeback_expr(*value, resolved)?;
                        }
                    }
                }

                if let Some(tail) = tail {
                    self.writeback_expr(*tail, resolved)?;
                }
            }

            Expr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.writeback_expr(*condition, resolved)?;
                self.writeback_expr(*then_branch, resolved)?;

                if let Some(else_branch) = else_branch {
                    self.writeback_expr(*else_branch, resolved)?;
                }
            }

            Expr::Call { args, .. } => {
                for arg in args {
                    self.writeback_expr(*arg, resolved)?;
                }
            }

            Expr::Group { inner } => {
                self.writeback_expr(*inner, resolved)?;
            }
        }

        resolved.insert(id, ty);
        Ok(ty)
    }

    pub(crate) fn writeback(
        mut self,
        body: ExprId,
        signature: FunctionSignature,
    ) -> SemaResult<SemanticFunction> {
        self.inference.apply_defaults();

        let mut resolved = HashMap::with_capacity(self.expr_types.len());

        self.writeback_expr(body, &mut resolved)?;

        let mut locals = IndexVec::with_capacity(self.locals.len());

        for local in std::mem::take(&mut self.locals) {
            locals.push(LocalInfo {
                name: local.name,
                type_span: local.type_span,
                type_id: self.resolve_type(local.ty, local.type_span.unwrap_or(local.name))?,
            });
        }

        Ok(SemanticFunction {
            signature,
            expr_types: resolved,
            bindings: self.bindings,
            locals,
            declarations: self.declarations,
        })
    }
}
