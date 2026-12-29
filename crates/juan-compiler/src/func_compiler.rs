use juan_ast::{Expr, ExprId, Literal, Op, Stmt, SyntaxTree, UnaryOp};
use juan_bytecode::{Chunk, Opcode};
use juan_sema::{Binding, SemanticFunction};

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
                    self.chunk.write_opcode(Opcode::PushInt);
                    self.chunk.write_i32(*i as i32);
                }

                Literal::Bool(b) => {
                    self.chunk.write_opcode(Opcode::PushBool);
                    self.chunk.write_u8(*b as u8);
                }
            },

            Expr::BinaryOp { op, left, right } => {
                self.compile_expr(*left);
                self.compile_expr(*right);

                let opcode = match op {
                    Op::Add => Opcode::Add,
                    Op::Sub => Opcode::Sub,
                    Op::Mul => Opcode::Mul,
                    Op::Div => Opcode::Div,
                    Op::Rem => Opcode::Rem,
                    Op::Eq => Opcode::Eq,
                    Op::Ne => Opcode::Ne,
                    Op::Ge => Opcode::Ge,
                    Op::Gt => Opcode::Gt,
                    Op::Le => Opcode::Le,
                    Op::Lt => Opcode::Lt,
                };

                self.chunk.write_opcode(opcode);
            }

            Expr::UnaryOp { op, operand } => {
                self.compile_expr(*operand);

                let opcode = match op {
                    UnaryOp::Neg => Opcode::Neg,
                    UnaryOp::Not => Opcode::Not,
                };

                self.chunk.write_opcode(opcode);
            }

            Expr::Block { statements, tail } => {
                for stmt in statements {
                    match stmt {
                        Stmt::ExprStmt(id) => {
                            self.compile_expr(*id);
                            self.chunk.write_opcode(Opcode::Pop);
                        }

                        Stmt::VariableDecl { name, value, .. } => {
                            self.compile_expr(*value);

                            let local = self.function.declarations[name];

                            self.chunk.write_opcode(Opcode::StoreLocal);
                            self.chunk.write_u32(local.0);
                        }
                    }
                }

                if let Some(tail) = tail {
                    self.compile_expr(*tail);
                } else {
                    self.chunk.write_opcode(Opcode::PushUnit);
                }
            }

            Expr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.compile_expr(*condition);

                let else_jump = self.chunk.emit_jump(Opcode::JumpIfFalse);

                self.compile_expr(*then_branch);

                let end_jump = self.chunk.emit_jump(Opcode::Jump);

                self.chunk.patch_jump(else_jump);

                if let Some(else_branch) = else_branch {
                    self.compile_expr(*else_branch);
                } else {
                    self.chunk.write_opcode(Opcode::PushUnit);
                }

                self.chunk.patch_jump(end_jump);
            }

            Expr::Identifier => {
                let Binding::Local(local) = &self.function.bindings[&id] else {
                    unreachable!("expected local binding");
                };

                self.chunk.write_opcode(Opcode::LoadLocal);
                self.chunk.write_u32(local.0);
            }

            // TODO: this currently only works for same-module calls
            Expr::Call { callee, args } => {
                let Binding::Function(func_id) = &self.function.bindings[callee] else {
                    unreachable!("expected function binding");
                };

                for arg in args {
                    self.compile_expr(*arg);
                }

                self.chunk.write_opcode(Opcode::Call);
                self.chunk.write_u32(func_id.0);
                self.chunk.write_u32(args.len() as u32);
            }
        }
    }

    pub fn finish(self) -> Chunk {
        self.chunk
    }
}
