use juan_ast::Stmt;

use crate::{InstructionKind, Rvalue, lower::FunctionLowerer};

impl FunctionLowerer<'_> {
    pub(super) fn lower_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::ExprStmt(id) => {
                self.lower_expr(*id);
            }

            Stmt::VariableDecl { name, value, .. } => {
                let destination = self.function.declarations[&name.span];
                let operand = self.lower_expr(*value);

                self.builder.emit(
                    InstructionKind::Assign {
                        destination,
                        value: Rvalue::Use(operand),
                    },
                    name.span,
                );
            }
        }
    }
}
