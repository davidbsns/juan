use std::collections::HashMap;

use juan_ast::{Expr, ExprId, Literal, Op, Stmt, SyntaxTree, UnaryOp};
use juan_bytecode::{Chunk, Opcode};
use juan_diagnostics::error::SpannedError;

use crate::{
    error::{CompileResult, CompilerError},
    func_table::FunctionTable,
};

pub(crate) struct FunctionCompiler<'a> {
    chunk: Chunk,
    ast: &'a SyntaxTree,
    src: &'a str,
    functions: &'a FunctionTable,
    scopes: Vec<HashMap<&'a str, u32>>,
    next_slot: u32,
}

pub(crate) struct CompiledBody {
    pub chunk: Chunk,
    pub local_count: u32,
}

impl<'a> FunctionCompiler<'a> {
    pub fn new(
        ast: &'a SyntaxTree,
        src: &'a str,
        functions: &'a FunctionTable,
        locals: HashMap<&'a str, u32>,
    ) -> Self {
        Self {
            chunk: Chunk::new(),
            ast,
            src,
            functions,
            scopes: vec![locals.clone()],
            next_slot: locals.len() as u32,
        }
    }

    pub fn compile_expr(&mut self, id: ExprId) -> CompileResult<()> {
        let node = &self.ast[id];

        match node.expr.clone() {
            Expr::Literal(literal) => match literal {
                Literal::Int(i) => {
                    self.chunk.write_opcode(Opcode::PushInt);
                    self.chunk.write_i32(i as i32);
                }

                Literal::Bool(b) => {
                    self.chunk.write_opcode(Opcode::PushBool);
                    self.chunk.write_u8(b as u8);
                }
            },

            Expr::BinaryOp { op, left, right } => {
                self.compile_expr(left)?;
                self.compile_expr(right)?;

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
                self.compile_expr(operand)?;

                let opcode = match op {
                    UnaryOp::Neg => Opcode::Neg,
                    UnaryOp::Not => Opcode::Not,
                };

                self.chunk.write_opcode(opcode);
            }

            Expr::Block { statements, tail } => {
                self.scopes.push(HashMap::new());
                for stmt in statements {
                    match stmt {
                        Stmt::ExprStmt(id) => {
                            self.compile_expr(id)?;
                            self.chunk.write_opcode(Opcode::Pop);
                        }
                        Stmt::VariableDecl { name, value, .. } => {
                            self.compile_expr(value)?;

                            let slot = self.next_slot;
                            let name_str = name.text(self.src);

                            let scope = self.scopes.last_mut().unwrap();

                            if scope.contains_key(name_str) {
                                return Err(SpannedError {
                                    kind: CompilerError::DuplicateVariableName(
                                        name_str.to_string(),
                                    ),
                                    span: name,
                                });
                            }

                            scope.insert(name_str, slot);

                            self.chunk.write_opcode(Opcode::StoreLocal);
                            self.chunk.write_u32(slot);

                            self.next_slot += 1;
                        }
                    }
                }

                if let Some(tail) = tail {
                    self.compile_expr(tail)?;
                } else {
                    self.chunk.write_opcode(Opcode::PushUnit);
                }
                self.scopes.pop();
            }

            Expr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.compile_expr(condition)?;

                let else_jump = self.chunk.emit_jump(Opcode::JumpIfFalse);

                self.compile_expr(then_branch)?;

                let end_jump = self.chunk.emit_jump(Opcode::Jump);

                self.chunk.patch_jump(else_jump);

                if let Some(else_branch) = else_branch {
                    self.compile_expr(else_branch)?;
                } else {
                    self.chunk.write_opcode(Opcode::PushUnit);
                }

                self.chunk.patch_jump(end_jump);
            }

            Expr::Identifier => {
                let ident_name = node.span.text(self.src);

                // TODO: error handling
                let slot = self
                    .scopes
                    .iter()
                    .rev()
                    .find_map(|scope| scope.get(ident_name))
                    .copied()
                    .ok_or(SpannedError {
                        kind: CompilerError::UndefinedVariable(ident_name.to_string()),
                        span: node.span,
                    })?;

                self.chunk.write_opcode(Opcode::LoadLocal);
                self.chunk.write_u32(slot);
            }

            // TODO: this currently only works for same-module calls
            Expr::Call { callee, args } => {
                let node = &self.ast[callee];
                if !matches!(node.expr, Expr::Identifier) {
                    return Err(SpannedError {
                        kind: CompilerError::InvalidCallee,
                        span: node.span,
                    });
                }

                let func_name = self.get_func_name(callee);
                let name = func_name.to_owned();
                let func_id = self.functions.get_id(func_name);

                let Some(func_id) = func_id else {
                    return Err(SpannedError {
                        kind: CompilerError::UnknownFunction(name),
                        span: node.span,
                    });
                };

                let func = self.functions.get_from_id(func_id);

                let Some(func) = func else {
                    return Err(SpannedError {
                        kind: CompilerError::UnknownFunction(name),
                        span: node.span,
                    });
                };

                if args.len() != func.params.len() {
                    return Err(SpannedError {
                        kind: CompilerError::ArgumentCountMismatch {
                            name,
                            expected: func.params.len() as u32,
                            actual: args.len() as u32,
                        },
                        span: node.span,
                    });
                }

                for arg in &args {
                    self.compile_expr(*arg)?;
                }

                self.chunk.write_opcode(Opcode::Call);
                self.chunk.write_u32(func_id);
                self.chunk.write_u32(args.len() as u32);
            }
        }

        Ok(())
    }

    fn get_func_name(&self, id: ExprId) -> &str {
        let node = &self.ast[id];

        node.span.text(self.src)
    }

    pub fn finish(self) -> CompiledBody {
        CompiledBody {
            chunk: self.chunk,
            local_count: self.next_slot,
        }
    }
}
