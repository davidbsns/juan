use juan_bytecode::{CompiledFunction, CompiledModule, Instruction};
use juan_sema::SemanticModule;

use crate::func_compiler::FunctionCompiler;

mod func_compiler;
mod instruction_selection;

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

    pub fn compile(&self, module: SemanticModule<'_>, src: &str) -> CompiledModule {
        let module_name = module.ast.decl.path_span.text(src);

        let mut functions = vec![];

        for (decl, func) in module.ast.functions.iter().zip(module.functions) {
            let mut function_compiler = FunctionCompiler::new(&module.ast.tree, &func);

            function_compiler.compile_expr(decl.body);

            let mut chunk = function_compiler.finish();
            chunk.emit(Instruction::Return {});

            functions.push(CompiledFunction {
                name: decl.name.text(src).to_owned(),
                chunk,
                signature: func.signature,
                local_count: func.locals.len() as u32,
            });
        }

        let lookup = module
            .lookup
            .into_iter()
            .map(|(name, id)| (name, id.0))
            .collect();

        CompiledModule {
            name: module_name.to_string(),
            functions,
            lookup,
        }
    }
}
