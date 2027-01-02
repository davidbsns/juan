use std::collections::HashMap;

use index_vec::IndexVec;
use juan_bytecode::{CompiledFunction, CompiledModule};
use juan_ir::Module;
use juan_span::Interner;

use crate::error::CompileResult;
use crate::func_compiler::FunctionCompiler;
use crate::validation::validate_module;

pub mod error;
mod func_compiler;
mod instruction_selection;
mod validation;

pub struct Compiler;

impl Default for Compiler {
    fn default() -> Self {
        Self::new()
    }
}

impl Compiler {
    pub fn new() -> Self {
        Self
    }

    pub fn compile(&self, module: Module, interner: &Interner) -> CompileResult<CompiledModule> {
        validate_module(&module)?;

        let mut functions = IndexVec::new();
        let mut lookup = HashMap::new();

        for func in module.functions {
            let chunk = FunctionCompiler::new(&func).compile();
            let name = interner.resolve(func.name).to_owned();

            let id = functions.push(CompiledFunction {
                name: name.clone(),
                chunk,
                signature: func.signature,
                local_count: func.locals.len() as u32,
            });

            lookup.insert(name, id);
        }

        Ok(CompiledModule {
            name: interner.resolve(module.name).to_owned(),
            functions,
            lookup,
            types: module.types,
        })
    }
}
