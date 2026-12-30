use std::collections::HashMap;

use juan_ast::{Expr, ExprId, FunctionDecl, ParamDecl, Stmt, SyntaxTree};
use juan_diagnostics::error::SpannedError;
use juan_span::Span;
use juan_types::FunctionSignature;

use crate::{
    Binding, FunctionId, LocalId, LocalInfo, SemanticFunction,
    error::{SemaError, SemaResult},
};

pub(crate) struct FunctionAnalyzer<'a> {
    ast: &'a SyntaxTree,
    src: &'a str,
    functions: &'a HashMap<&'a str, FunctionId>,
    signatures: &'a [FunctionSignature],

    scopes: Vec<HashMap<&'a str, LocalId>>,
    bindings: HashMap<ExprId, Binding>,
    locals: Vec<LocalInfo>,
    declarations: HashMap<Span, LocalId>,
}

impl<'a> FunctionAnalyzer<'a> {
    pub fn new(
        ast: &'a SyntaxTree,
        src: &'a str,
        functions: &'a HashMap<&'a str, FunctionId>,
        signatures: &'a [FunctionSignature],
    ) -> Self {
        Self {
            ast,
            src,
            functions,
            signatures,

            scopes: vec![HashMap::new()],
            bindings: HashMap::new(),
            locals: Vec::new(),
            declarations: HashMap::new(),
        }
    }

    pub fn analyze(&mut self, func: &FunctionDecl) -> SemaResult<()> {
        self.register_parameters(&func.params)?;
        self.analyze_expr(func.body)?;

        Ok(())
    }

    fn register_parameters(&mut self, params: &[ParamDecl]) -> SemaResult<()> {
        for param in params {
            self.declare_local(param.name, SemaError::DuplicateParameterName)?;
        }

        Ok(())
    }

    fn analyze_expr(&mut self, id: ExprId) -> SemaResult<()> {
        let node = &self.ast[id];

        match &node.expr {
            Expr::Literal(_) => {}
            Expr::BinaryOp { left, right, .. } => {
                self.analyze_expr(*left)?;
                self.analyze_expr(*right)?;
            }
            Expr::UnaryOp { operand, .. } => self.analyze_expr(*operand)?,

            Expr::Block { statements, tail } => {
                self.scopes.push(HashMap::new());

                for stmt in statements {
                    match stmt {
                        Stmt::ExprStmt(id) => self.analyze_expr(*id)?,

                        Stmt::VariableDecl { name, value, .. } => {
                            self.analyze_expr(*value)?;
                            self.declare_local(*name, SemaError::DuplicateVariableName)?;
                        }
                    }
                }

                if let Some(tail) = tail {
                    self.analyze_expr(*tail)?;
                }
                self.scopes.pop();
            }

            Expr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.analyze_expr(*condition)?;
                self.analyze_expr(*then_branch)?;

                if let Some(else_branch) = else_branch {
                    self.analyze_expr(*else_branch)?;
                }
            }

            Expr::Identifier => {
                let ident_name = node.span.text(self.src);

                let local = self
                    .scopes
                    .iter()
                    .rev()
                    .find_map(|scope| scope.get(ident_name))
                    .copied()
                    .ok_or_else(|| SpannedError {
                        kind: SemaError::UndefinedVariable(ident_name.to_string()),
                        span: node.span,
                    })?;

                let binding = Binding::Local(local);

                self.bindings.insert(id, binding);
            }

            Expr::Call { callee, args } => {
                let node = &self.ast[*callee];
                if !matches!(node.expr, Expr::Identifier) {
                    return Err(SpannedError {
                        kind: SemaError::InvalidCallee,
                        span: node.span,
                    });
                }

                let func_name = node.span.text(self.src);
                let name = func_name.to_owned();
                let func_id = self.functions.get(func_name);

                let Some(func_id) = func_id else {
                    return Err(SpannedError {
                        kind: SemaError::UnknownFunction(name),
                        span: node.span,
                    });
                };

                let func = self.signatures.get(func_id.0 as usize);

                let Some(func) = func else {
                    return Err(SpannedError {
                        kind: SemaError::UnknownFunction(name),
                        span: node.span,
                    });
                };

                if args.len() != func.parameter_types.len() {
                    return Err(SpannedError {
                        kind: SemaError::ArgumentCountMismatch {
                            name,
                            expected: func.parameter_types.len() as u32,
                            actual: args.len() as u32,
                        },
                        span: node.span,
                    });
                }

                for arg in args {
                    self.analyze_expr(*arg)?;
                }

                self.bindings.insert(*callee, Binding::Function(*func_id));
            }
        }

        Ok(())
    }

    fn declare_local(
        &mut self,
        name: Span,
        duplicate: fn(String) -> SemaError,
    ) -> SemaResult<LocalId> {
        let ident = name.text(self.src);
        let scope = self.scopes.last_mut().unwrap();

        if scope.contains_key(ident) {
            return Err(SpannedError {
                kind: duplicate(ident.to_owned()),
                span: name,
            });
        }

        let id = LocalId(self.locals.len() as u32);

        self.declarations.insert(name, id);

        self.locals.push(LocalInfo { name });
        scope.insert(ident, id);

        Ok(id)
    }

    pub fn finish(self, signature: FunctionSignature) -> SemanticFunction {
        SemanticFunction {
            signature,
            bindings: self.bindings,
            locals: self.locals,
            declarations: self.declarations,
        }
    }
}
