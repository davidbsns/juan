use crate::{FloatType, IntType, Signedness};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TypeKind {
    Int(IntType),
    Float(FloatType),
    Bool,
    Unit,
}

impl TypeKind {
    pub fn is_integer(&self) -> bool {
        matches!(self, Self::Int(_))
    }

    pub fn is_float(&self) -> bool {
        matches!(self, Self::Float(_))
    }

    pub fn is_numeric(&self) -> bool {
        self.is_integer() || self.is_float()
    }

    pub fn is_signed_integer(&self) -> bool {
        matches!(
            self,
            Self::Int(int) if int.signedness == Signedness::Signed
        )
    }
}
