use index_vec::IndexVec;
use juan_span::Symbol;
use juan_types::{FunctionId, TypeId, TypeKind};

use crate::function::Function;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: Symbol,
    pub functions: IndexVec<FunctionId, Function>,
    pub types: IndexVec<TypeId, TypeKind>,
}
