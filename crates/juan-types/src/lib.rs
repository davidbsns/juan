use serde::{Deserialize, Serialize};

mod kind;
mod macros;
mod numeric;
mod primitives;
mod signature;
mod table;

pub use kind::TypeKind;
pub use numeric::{IntType, Sign, Signedness};
pub use primitives::{FloatType, IntWidth, PrimitiveTypes};
pub use signature::FunctionSignature;
pub use table::TypeTable;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TypeId(pub u32);
