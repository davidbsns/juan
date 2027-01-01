use std::collections::HashMap;

use juan_ast::TypeRef;
use juan_diagnostics::error::SpannedError;
use juan_span::{Interner, Symbol};
use juan_types::TypeId;

use crate::error::{SemaError, SemaResult};

#[derive(Debug, Clone)]
pub struct TypeResolver<'a> {
    names: HashMap<Symbol, TypeId>,
    interner: &'a Interner,
}

impl<'a> TypeResolver<'a> {
    pub fn new(names: HashMap<Symbol, TypeId>, interner: &'a Interner) -> Self {
        Self { names, interner }
    }

    pub fn resolve(&self, name: Symbol) -> Option<TypeId> {
        self.names.get(&name).copied()
    }

    pub fn resolve_type(&self, type_ref: &TypeRef) -> SemaResult<TypeId> {
        let name = type_ref.name;

        self.resolve(name.symbol).ok_or_else(|| SpannedError {
            kind: SemaError::UnknownType(self.interner.resolve(name.symbol).to_owned()),
            span: name.span,
        })
    }
}
