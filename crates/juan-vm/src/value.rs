use juan_sema::types::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Value {
    I32(i32),
    Bool(bool),
    Unit,
}

impl Value {
    pub fn kind(&self) -> Type {
        match self {
            Value::I32(_) => Type::I32,
            Value::Bool(_) => Type::Bool,
            Value::Unit => Type::Unit,
        }
    }
}
