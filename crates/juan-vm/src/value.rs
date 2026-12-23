use juan_bytecode::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Value {
    I32(i32),
    Unit,
}

impl Value {
    pub fn kind(&self) -> Type {
        match self {
            Value::I32(_) => Type::I32,
            Value::Unit => Type::Unit,
        }
    }
}
