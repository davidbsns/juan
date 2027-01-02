use juan_types::{FloatType, IntType, TypeKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MachineType {
    Int(IntType),
    Float(FloatType),
    Bool,
    Unit,
}

impl From<TypeKind> for MachineType {
    fn from(kind: TypeKind) -> Self {
        match kind {
            TypeKind::Int(i) => MachineType::Int(i),
            TypeKind::Float(f) => MachineType::Float(f),
            TypeKind::Bool => MachineType::Bool,
            TypeKind::Unit => MachineType::Unit,
        }
    }
}
