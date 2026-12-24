use juan_bytecode::CompiledModule;
use juan_compiler::Compiler;
use juan_lexer::Lexer;
use juan_parser::Parser;
pub use juan_vm::{VM, value::Value};

use crate::error::JuanError;

pub mod error;

pub fn compile(input: &str) -> Result<CompiledModule, JuanError> {
    let mut lexer = Lexer::new(input);
    let module = Parser::new(&mut lexer)?.parse()?;

    let compiler = Compiler::new();

    let module = compiler.compile(&module, input)?;

    Ok(module)
}
