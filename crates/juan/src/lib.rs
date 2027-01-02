use juan_bytecode::CompiledModule;
use juan_compiler::Compiler;
use juan_parser::Parser;
use juan_sema::analyzer::Analyzer;
use juan_span::Interner;
pub use juan_vm::{VM, value::Value};

pub mod error;

use crate::error::JuanError;

pub fn compile(input: &str) -> Result<CompiledModule, JuanError> {
    let mut interner = Interner::new();
    let module = Parser::new(input, &mut interner)?.parse()?;

    let compiler = Compiler::new();

    let semantic = Analyzer::new(&module, &mut interner).analyze()?;
    let ir = juan_ir::lower(semantic, &mut interner);
    let compiled = compiler.compile(ir, &interner)?;

    Ok(compiled)
}
