use index_vec::IndexVec;
use juan_types::{PrimitiveTypes, TypeId, TypeTable};

use variable::InferVariable;
pub(crate) use variable::{InferId, InferKind, InferType};

pub mod error;
mod unify;
mod variable;

#[cfg(test)]
mod tests;

pub(crate) struct InferenceContext<'a> {
    types: &'a TypeTable,
    primitives: &'a PrimitiveTypes,

    variables: IndexVec<InferId, InferVariable>,
}

impl<'a> InferenceContext<'a> {
    pub fn new(types: &'a TypeTable, primitives: &'a PrimitiveTypes) -> Self {
        Self {
            types,
            primitives,
            variables: IndexVec::new(),
        }
    }

    fn fresh(&mut self, kind: InferKind) -> InferType {
        let parent = self.variables.next_idx();

        let id = self.variables.push(InferVariable {
            parent,
            rank: 0,
            kind,
            binding: None,
        });

        InferType::Variable(id)
    }

    pub fn fresh_variable(&mut self) -> InferType {
        self.fresh(InferKind::General)
    }

    pub fn fresh_integer(&mut self) -> InferType {
        self.fresh(InferKind::Integer)
    }

    pub fn resolve(&mut self, ty: InferType) -> Option<TypeId> {
        match ty {
            InferType::Known(id) => Some(id),
            InferType::Variable(id) => {
                let root = self.find(id);
                self.variables[root].binding
            }
        }
    }

    pub fn apply_defaults(&mut self) {
        for (id, var) in self.variables.iter_mut_enumerated() {
            if var.parent == id && var.binding.is_none() {
                var.binding = var.kind.default_type(self.primitives);
            }
        }
    }
}
