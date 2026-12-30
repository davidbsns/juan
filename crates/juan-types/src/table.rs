use std::collections::HashMap;

use crate::{TypeId, TypeKind};

#[derive(Debug, Clone, Default)]
pub struct TypeTable {
    types: Vec<TypeKind>,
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

        let id = TypeId(self.types.len() as u32);

        self.types.push(kind);
        self.interned.insert(kind, id);

        id
    }

    pub fn into_kinds(self) -> Vec<TypeKind> {
        self.types
    }

    pub fn get(&self, id: TypeId) -> &TypeKind {
        &self.types[id.0 as usize]
    }
}
