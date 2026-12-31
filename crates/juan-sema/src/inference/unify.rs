use juan_types::TypeId;

use crate::inference::{
    InferId, InferType,
    error::{InferResult, InferenceError},
};

use super::InferenceContext;

impl InferenceContext<'_> {
    pub(crate) fn unify(&mut self, expected: InferType, found: InferType) -> InferResult<()> {
        if let (Some(expected), Some(found)) = (self.resolve(expected), self.resolve(found))
            && expected != found
        {
            return Err(InferenceError::TypeMismatch { expected, found });
        }

        match (expected, found) {
            (InferType::Known(_), InferType::Known(_)) => Ok(()),

            (InferType::Variable(lhs), InferType::Variable(rhs)) => self.union(lhs, rhs),

            (InferType::Known(ty), InferType::Variable(id))
            | (InferType::Variable(id), InferType::Known(ty)) => self.bind(id, ty),
        }
    }

    pub(super) fn find(&mut self, id: InferId) -> InferId {
        let parent = self.variables[id].parent;

        if parent != id {
            self.variables[id].parent = self.find(parent);
        }

        self.variables[id].parent
    }

    fn bind(&mut self, id: InferId, ty: TypeId) -> InferResult<()> {
        let root_id = self.find(id);
        let root = &mut self.variables[root_id];

        if let Some(existing) = root.binding
            && existing != ty
        {
            return Err(InferenceError::TypeMismatch {
                expected: ty,
                found: existing,
            });
        }

        if !root.kind.accepts(self.types.get(ty)) {
            return Err(InferenceError::ConstraintMismatch {
                expected: root.kind,
                found: ty,
            });
        }

        root.binding = Some(ty);

        Ok(())
    }

    // this is some bs bruh
    fn union(&mut self, lhs: InferId, rhs: InferId) -> InferResult<()> {
        let lhs_root = self.find(lhs);
        let rhs_root = self.find(rhs);

        if lhs_root == rhs_root {
            return Ok(());
        }

        let lhs = self.variables[lhs_root];
        let rhs = self.variables[rhs_root];

        if let (Some(expected), Some(found)) = (lhs.binding, rhs.binding)
            && expected != found
        {
            return Err(InferenceError::TypeMismatch { expected, found });
        }

        let binding = lhs.binding.or(rhs.binding);
        let kind = lhs.kind.merge(rhs.kind);

        if let Some(ty) = binding
            && !kind.accepts(self.types.get(ty))
        {
            return Err(InferenceError::ConstraintMismatch {
                expected: kind,
                found: ty,
            });
        }

        let (parent, child) = if lhs.rank >= rhs.rank {
            (lhs_root, rhs_root)
        } else {
            (rhs_root, lhs_root)
        };

        self.variables[child].parent = parent;

        let root = &mut self.variables[parent];

        root.kind = kind;
        root.binding = binding;

        if lhs.rank == rhs.rank {
            root.rank += 1;
        }

        Ok(())
    }
}
