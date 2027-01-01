use juan_ast::{Expr, ExprId, Literal, Stmt, SyntaxTree, UnaryOp};
use juan_bytecode::{Chunk, Instruction, JumpKind};
use juan_sema::{Binding, SemanticFunction};

use crate::instruction_selection::{binary_instruction, unary_instruction};

pub(crate) struct FunctionCompiler<'a> {
    chunk: Chunk,
    ast: &'a SyntaxTree,
    function: &'a SemanticFunction,
}

impl<'a> FunctionCompiler<'a> {
    pub fn new(ast: &'a SyntaxTree, function: &'a SemanticFunction) -> Self {
        Self {
            chunk: Chunk::new(),
            ast,
            function,
        }
    }

    pub fn compile_expr(&mut self, id: ExprId) {
        let node = &self.ast[id];

        match &node.expr {
            Expr::Literal(literal) => match literal {
                Literal::Int(i) => {
                    self.chunk.emit(Instruction::PushInt {
                        value: i32::try_from(*i).expect("integer literal checked by sema"),
                    });
                }

                Literal::Bool(b) => {
                    self.chunk.emit(Instruction::PushBool { value: *b as u8 });
                }
            },

            Expr::BinaryOp { op, left, right } => {
                self.compile_expr(*left);
                self.compile_expr(*right);
                self.chunk.emit(binary_instruction(*op));
            }

            Expr::UnaryOp { op, operand } => {
                if *op == UnaryOp::Neg
                    && self.ast[self.ast.ungroup(*operand)].expr
                        == Expr::Literal(Literal::Int(1 << 31))
                {
                    self.chunk.emit(Instruction::PushInt { value: i32::MIN });
                } else {
                    self.compile_expr(*operand);
                    self.chunk.emit(unary_instruction(*op));
                }
            }

            Expr::Block { statements, tail } => {
                for stmt in statements {
                    match stmt {
                        Stmt::ExprStmt(id) => {
                            self.compile_expr(*id);
                            self.chunk.emit(Instruction::Pop {})
                        }

                        Stmt::VariableDecl { name, value, .. } => {
                            self.compile_expr(*value);

                            let local = self.function.declarations[&name.span];

                            self.chunk
                                .emit(Instruction::StoreLocal { slot: local.raw() });
                        }
                    }
                }

                if let Some(tail) = tail {
                    self.compile_expr(*tail);
                } else {
                    self.chunk.emit(Instruction::PushUnit {});
                }
            }

            Expr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.compile_expr(*condition);

                let else_jump = self.chunk.emit_jump(JumpKind::IfFalse);

                self.compile_expr(*then_branch);

                let end_jump = self.chunk.emit_jump(JumpKind::Always);

                self.chunk.patch_jump(else_jump);

                if let Some(else_branch) = else_branch {
                    self.compile_expr(*else_branch);
                } else {
                    self.chunk.emit(Instruction::PushUnit {});
                }

                self.chunk.patch_jump(end_jump);
            }

            Expr::Identifier(_) => {
                let Binding::Local(local) = &self.function.bindings[&id] else {
                    unreachable!("expected local binding");
                };

                self.chunk
                    .emit(Instruction::LoadLocal { slot: local.raw() });
            }

            // TODO: this currently only works for same-module calls
            Expr::Call { callee, args } => {
                let Binding::Function(func_id) = &self.function.bindings[callee] else {
                    unreachable!("expected function binding");
                };

                for arg in args {
                    self.compile_expr(*arg);
                }

                self.chunk.emit(Instruction::Call {
                    function: func_id.raw(),
                    arguments: args.len() as u32,
                });
            }

            Expr::Group { inner } => self.compile_expr(*inner),
        }
    }

    pub fn finish(self) -> Chunk {
        self.chunk
    }
}
