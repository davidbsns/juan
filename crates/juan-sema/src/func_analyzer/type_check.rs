use juan_ast::{BinaryOp, UnaryOp};
use juan_diagnostics::error::SpannedError;
use juan_span::Span;
use juan_types::{TypeId, TypeKind};

use crate::{
    error::{DiagnosticType, SemaError, SemaResult},
    inference::{InferKind, InferType, error::InferenceError},
};

use super::FunctionAnalyzer;

impl<'a> FunctionAnalyzer<'a> {
    pub(super) fn check_binary_op(
        &self,
        op: BinaryOp,
        ty: TypeId,
        span: Span,
    ) -> SemaResult<TypeId> {
        let kind = self.ctx.types.get(ty);

        match op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem
                if kind.is_integer() =>
            {
                Ok(ty)
            }

            BinaryOp::Gt | BinaryOp::Ge | BinaryOp::Lt | BinaryOp::Le if kind.is_integer() => {
                Ok(self.ctx.primitives.bool)
            }

            BinaryOp::Eq | BinaryOp::Ne if kind.is_integer() || matches!(kind, TypeKind::Bool) => {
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

    pub(super) fn unify(
        &mut self,
        expected: InferType,
        found: InferType,
        span: Span,
    ) -> SemaResult<()> {
        self.inference.unify(expected, found).map_err(|err| {
            let known = |id| DiagnosticType::Known(*self.ctx.types.get(id));
            let (expected, found) = match err {
                InferenceError::TypeMismatch { expected, found } => (known(expected), known(found)),
                InferenceError::ConstraintMismatch {
                    expected: kind,
                    found,
                } => {
                    let constraint = match kind {
                        InferKind::Integer => DiagnosticType::Integer,
                        InferKind::General => unreachable!("general variables accept every type"),
                    };

                    if self.inference.resolve(expected).is_some() {
                        (known(found), constraint)
                    } else {
                        (constraint, known(found))
                    }
                }
            };

            SpannedError {
                kind: SemaError::TypeMismatch { expected, found },
                span,
            }
        })
    }
}
