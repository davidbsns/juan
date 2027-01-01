use juan_types::IntType;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Constant {
    Int { bits: u128, ty: IntType },
    Bool(bool),
    Unit,
}
