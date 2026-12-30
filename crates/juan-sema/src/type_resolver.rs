use std::collections::HashMap;

use juan_ast::TypeRef;
use juan_diagnostics::error::SpannedError;
use juan_types::{PrimitiveTypes, TypeId};

use crate::error::{SemaError, SemaResult};

#[derive(Debug, Clone)]
pub struct TypeResolver {
    names: HashMap<String, TypeId>,
}

impl TypeResolver {
    pub fn new(primitives: &PrimitiveTypes) -> Self {
        Self {
            names: primitives
                .iter()
                .map(|(name, id)| (name.to_owned(), id))
                .collect(),
        }
    }

    pub fn resolve(&self, name: &str) -> Option<TypeId> {
        self.names.get(name).copied()
    }

    pub fn resolve_type(&self, type_ref: &TypeRef, src: &str) -> SemaResult<TypeId> {
        let name = type_ref.name.text(src);

        self.resolve(name).ok_or_else(|| SpannedError {
            kind: SemaError::UnknownType(name.to_owned()),
            span: type_ref.name,
        })
    }
}
