use index_vec::IndexVec;
use juan_bytecode::{CompiledFunction, CompiledModule, Instruction};
use juan_diagnostics::error::SpannedError;
use juan_sema::SemanticModule;
use juan_span::Interner;
use juan_types::{IntType, TypeKind};

use crate::error::{CompileResult, CompilerError};
use crate::func_compiler::FunctionCompiler;

pub mod error;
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

    // TODO: this should be done in IR
    fn validate_types(module: &SemanticModule<'_>) -> CompileResult<()> {
        for (decl, func) in module.ast.functions.iter().zip(&module.functions) {
            let return_ident = decl.return_type.as_ref().map_or(decl.name, |ty| ty.name);
            for (id, span) in func
                .locals
                .iter()
                .map(|local| (local.type_id, local.type_span.unwrap_or(local.name)))
                .chain([(func.signature.return_type, return_ident.span)])
            {
                let kind = *module.types.get(id);
                if !matches!(
                    kind,
                    TypeKind::Int(IntType::I32) | TypeKind::Bool | TypeKind::Unit
                ) {
                    return Err(SpannedError {
                        kind: CompilerError::UnsupportedType(kind),
                        span,
                    });
                }
            }
        }

        Ok(())
    }

    pub fn compile(
        &self,
        module: SemanticModule<'_>,
        interner: &Interner,
    ) -> CompileResult<CompiledModule> {
        Self::validate_types(&module)?;
        let module_name = module.ast.decl.path.to_dotted_format(interner);
        let mut functions = IndexVec::new();

        for (decl, func) in module.ast.functions.iter().zip(module.functions) {
            let mut function_compiler = FunctionCompiler::new(&module.ast.tree, &func);

            function_compiler.compile_expr(decl.body);

            let mut chunk = function_compiler.finish();
            chunk.emit(Instruction::Return {});

            functions.push(CompiledFunction {
                name: interner.resolve(decl.name.symbol).to_owned(),
                chunk,
                signature: func.signature,
                local_count: func.locals.len() as u32,
            });
        }

        let lookup = module
            .lookup
            .into_iter()
            .map(|(symbol, id)| (interner.resolve(symbol).to_owned(), id))
            .collect();

        Ok(CompiledModule {
            name: module_name.to_string(),
            functions,
            lookup,
            types: module.types.into_kinds(),
        })
    }
}
