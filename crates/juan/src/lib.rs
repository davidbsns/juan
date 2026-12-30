use juan_bytecode::CompiledModule;
use juan_compiler::Compiler;
use juan_lexer::Lexer;
use juan_parser::Parser;
use juan_sema::analyzer::Analyzer;
pub use juan_vm::{VM, value::Value};

pub mod error;

use crate::error::JuanError;

pub fn compile(input: &str) -> Result<CompiledModule, JuanError> {
    let mut lexer = Lexer::new(input);
    let module = Parser::new(&mut lexer)?.parse()?;

    let module = Analyzer::new(&module, input).analyze()?;

    let compiler = Compiler::new();

    let module = compiler.compile(module, input)?;

    Ok(module)
}
