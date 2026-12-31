mod ids;
mod kind;
mod macros;
mod numeric;
mod primitives;
mod signature;
mod table;

pub use ids::{FunctionId, LocalId, ModuleId, TypeId};
pub use kind::TypeKind;
pub use numeric::{IntType, Sign, Signedness};
pub use primitives::{FloatType, IntWidth, PrimitiveTypes};
pub use signature::FunctionSignature;
pub use table::TypeTable;
