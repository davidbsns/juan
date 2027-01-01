use juan_bytecode::CompiledModule;
use juan_compiler::Compiler;
use juan_lexer::Lexer;
use juan_parser::Parser;
use juan_sema::analyzer::Analyzer;
use juan_span::Interner;
pub use juan_vm::{VM, value::Value};

pub mod error;

use crate::error::JuanError;

pub fn compile(input: &str) -> Result<CompiledModule, JuanError> {
    let mut lexer = Lexer::new(input);
    let mut interner = Interner::new();
    let module = Parser::new(&mut lexer, &mut interner)?.parse()?;

    let module = Analyzer::new(&module, &mut interner).analyze()?;

    let compiler = Compiler::new();

    let module = compiler.compile(module, &interner)?;

    Ok(module)
}
