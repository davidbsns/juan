use std::ops::{Deref, DerefMut};

use la_arena::Arena;

use crate::{Expr, ExprId, ExprNode};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SyntaxTree(Arena<ExprNode>);

impl SyntaxTree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ungroup(&self, mut id: ExprId) -> ExprId {
        while let Expr::Group { inner } = &self[id].expr {
            id = *inner
        }

        id
    }
}

impl Deref for SyntaxTree {
    type Target = Arena<ExprNode>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for SyntaxTree {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
