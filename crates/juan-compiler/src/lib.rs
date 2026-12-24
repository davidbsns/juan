use std::{collections::HashMap, fs};

use juan_ast::{FunctionDecl, ParsedModule, TypeRef};
use juan_bytecode::{CompiledFunction, CompiledModule, FunctionSignature, Opcode, Type};

use crate::{error::CompilerError, func_compiler::FunctionCompiler, func_table::FunctionTable};

pub mod error;
mod func_compiler;
mod func_table;

pub struct Compiler;

impl Compiler {
    pub fn new() -> Self {
        Self
    }

    pub fn emit(&self, module: &CompiledModule) -> Result<(), CompilerError> {
        fs::create_dir_all(".jbin")?;

        for func in module.functions.iter() {
            // is this expensive?
            let chunk = func.chunk.clone();

            // TODO: make it create subdirectories based on the submodules (game.player -> game/player.jbin)
            fs::write(format!("./.jbin/{}.jbin", module.name), chunk.bytes())?;
        }

        Ok(())
    }

    fn resolve_type(&self, type_ref: &TypeRef, src: &str) -> Result<Type, CompilerError> {
        match type_ref.name.text(src) {
            "i32" => Ok(Type::I32),
            "bool" => Ok(Type::Bool),
            unknown => Err(CompilerError::UnknownType(unknown.to_owned())),
        }
    }

    fn resolve_signature(
        &self,
        func: &FunctionDecl,
        src: &str,
    ) -> Result<FunctionSignature, CompilerError> {
        let parameter_types = func
            .params
            .iter()
            .map(|param| self.resolve_type(&param.ty, src))
            .collect::<Result<Vec<_>, _>>()?;

        let return_type = match &func.return_type {
            Some(ty) => self.resolve_type(ty, src)?,
            None => Type::Unit,
        };

        Ok(FunctionSignature {
            parameter_types,
            return_type,
        })
    }

    pub fn compile(
        &self,
        module: &ParsedModule,
        src: &str,
    ) -> Result<CompiledModule, CompilerError> {
        let (module_start, module_len) = module.decl.path_span.unpack();
        let module_name = &src[module_start..module_start + module_len];

        let mut functions = vec![];

        let mut function_table = FunctionTable::new();

        for func in module.functions.iter() {
            function_table.add(func.name.text(src).to_string(), func.clone())?;
        }

        for func in module.functions.iter() {
            let mut params: HashMap<&str, u32> = HashMap::new();

            for param in func.params.iter() {
                let param_name = param.name.text(src);

                if params.contains_key(param_name) {
                    return Err(CompilerError::DuplicateParameterName(param_name.to_owned()));
                }

                params.insert(param_name, params.len() as u32);
            }

            let mut function_compiler =
                FunctionCompiler::new(&module.tree, src, &function_table, params);
            function_compiler.compile_expr(func.body)?;

            let compiled_body = function_compiler.finish();
            let mut chunk = compiled_body.chunk;
            let local_count = compiled_body.local_count;

            chunk.write_opcode(Opcode::Return);

            let signature = self.resolve_signature(func, src)?;

            let name = func.name.text(src).to_string();

            functions.push(CompiledFunction {
                name: name.clone(),
                chunk,
                signature,
                local_count,
            });
        }

        Ok(CompiledModule {
            name: String::from(module_name),
            functions,
            lookup: function_table.into_lookup(),
        })
    }
}
