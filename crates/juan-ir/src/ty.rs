use juan_types::{FloatType, IntType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MachineType {
    Int(IntType),
    Float(FloatType),
    Bool,
    Unit,
}
