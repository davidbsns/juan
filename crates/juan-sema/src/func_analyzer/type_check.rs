use juan_ast::{Op, UnaryOp};
use juan_diagnostics::error::SpannedError;
use juan_span::Span;
use juan_types::{TypeId, TypeKind};

use crate::error::{SemaError, SemaResult};

use super::FunctionAnalyzer;

impl<'a> FunctionAnalyzer<'a> {
    pub(super) fn check_binary_op(&self, op: Op, ty: TypeId, span: Span) -> SemaResult<TypeId> {
        let kind = self.ctx.types.get(ty);

        match op {
            Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Rem if kind.is_integer() => Ok(ty),

            Op::Gt | Op::Ge | Op::Lt | Op::Le if kind.is_integer() => Ok(self.ctx.primitives.bool),

            Op::Eq | Op::Ne if kind.is_integer() || matches!(kind, TypeKind::Bool) => {
                Ok(self.ctx.primitives.bool)
            }

            _ => Err(SpannedError {
                kind: SemaError::InvalidBinaryOperator { op, ty: *kind },
                span,
            }),
        }
    }

    pub(super) fn check_unary_op(&self, op: UnaryOp, ty: TypeId, span: Span) -> SemaResult<TypeId> {
        let kind = self.ctx.types.get(ty);

        match op {
            UnaryOp::Neg if kind.is_signed_integer() || kind.is_float() => Ok(ty),

            UnaryOp::Not if matches!(kind, TypeKind::Bool) => Ok(self.ctx.primitives.bool),

            _ => Err(SpannedError {
                kind: SemaError::InvalidUnaryOperator { op, ty: *kind },
                span,
            }),
        }
    }

    pub(super) fn check_type(&self, expected: TypeId, found: TypeId, span: Span) -> SemaResult<()> {
        if expected != found {
            return Err(SpannedError {
                kind: SemaError::TypeMismatch {
                    expected: *self.ctx.types.get(expected),
                    found: *self.ctx.types.get(found),
                },
                span,
            });
        }

        Ok(())
    }
}
