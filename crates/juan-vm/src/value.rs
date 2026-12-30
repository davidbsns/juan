use juan_types::{IntType, TypeKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Value {
    I32(i32),
    Bool(bool),
    Unit,
}

impl Value {
    pub fn kind(&self) -> TypeKind {
        match self {
            Value::I32(_) => TypeKind::Int(IntType::I32),
            Value::Bool(_) => TypeKind::Bool,
            Value::Unit => TypeKind::Unit,
        }
    }
}
