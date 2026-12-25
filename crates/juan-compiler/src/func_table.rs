use std::collections::HashMap;

use juan_ast::FunctionDecl;
use juan_diagnostics::error::SpannedError;

use crate::error::{CompileResult, CompilerError};

pub(crate) struct FunctionTable {
    decls: Vec<FunctionDecl>,
    lookup: HashMap<String, u32>,
}

impl FunctionTable {
    pub fn new() -> Self {
        Self {
            decls: vec![],
            lookup: HashMap::new(),
        }
    }

    pub fn add(&mut self, name: String, func: FunctionDecl) -> CompileResult<()> {
        if self.lookup.contains_key(&name) {
            return Err(SpannedError {
                kind: CompilerError::DuplicateFunctionName(name),
                span: func.name,
            });
        }

        self.lookup.insert(name, self.decls.len() as u32);
        self.decls.push(func);

        Ok(())
    }

    pub fn get_from_id(&self, func_id: u32) -> Option<&FunctionDecl> {
        self.decls.get(func_id as usize)
    }

    pub fn get_id(&self, name: &str) -> Option<u32> {
        self.lookup.get(name).cloned()
    }

    pub fn into_lookup(self) -> HashMap<String, u32> {
        self.lookup
    }
}
