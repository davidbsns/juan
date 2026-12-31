use std::collections::HashMap;

use index_vec::IndexVec;

use crate::{TypeId, TypeKind};

#[derive(Debug, Clone, Default)]
pub struct TypeTable {
    types: IndexVec<TypeId, TypeKind>,
    interned: HashMap<TypeKind, TypeId>,
}

impl TypeTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn intern(&mut self, kind: TypeKind) -> TypeId {
        if let Some(&id) = self.interned.get(&kind) {
            return id;
        }

        let id = self.types.push(kind);
        self.interned.insert(kind, id);

        id
    }

    pub fn into_kinds(self) -> IndexVec<TypeId, TypeKind> {
        self.types
    }

    pub fn get(&self, id: TypeId) -> &TypeKind {
        &self.types[id]
    }
}
