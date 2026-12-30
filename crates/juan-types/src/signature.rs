use serde::{Deserialize, Serialize};

use crate::TypeId;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct FunctionSignature {
    pub parameter_types: Vec<TypeId>,
    pub return_type: TypeId,
}
