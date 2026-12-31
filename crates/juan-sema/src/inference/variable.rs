use index_vec::define_index_type;
use juan_types::{PrimitiveTypes, TypeId, TypeKind};

define_index_type! {
    pub struct InferId = u32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InferType {
    Known(TypeId),
    Variable(InferId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InferKind {
    General,
    Integer,
}

impl InferKind {
    pub fn accepts(self, ty: &TypeKind) -> bool {
        match self {
            Self::General => true,
            Self::Integer => ty.is_integer(),
        }
    }

    pub fn default_type(self, primitives: &PrimitiveTypes) -> Option<TypeId> {
        match self {
            Self::General => None,
            Self::Integer => Some(primitives.i32),
        }
    }

    pub fn merge(self, other: Self) -> Self {
        match (self, other) {
            (Self::General, kind) | (kind, Self::General) => kind,
            (Self::Integer, Self::Integer) => Self::Integer,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct InferVariable {
    pub parent: InferId,
    pub rank: u32,
    pub kind: InferKind,
    pub binding: Option<TypeId>,
}
