use juan_types::TypeId;

use crate::inference::variable::InferKind;

#[derive(Debug, thiserror::Error)]
pub(crate) enum InferenceError {
    #[error("type mismatch")]
    TypeMismatch { expected: TypeId, found: TypeId },

    #[error("type does not satisfy constraint")]
    ConstraintMismatch { expected: InferKind, found: TypeId },
}

pub(crate) type InferResult<T> = Result<T, InferenceError>;
