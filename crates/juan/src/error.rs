use juan_compiler::error::CompilerError;
use juan_diagnostics::error::SpannedError;
use juan_parser::error::ParserError;
use juan_vm::error::VMError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum JuanError {
    #[error("parser error: {0}")]
    Parser(#[from] SpannedError<ParserError>),

    #[error("compiler error: {0}")]
    Compiler(#[from] SpannedError<CompilerError>),

    #[error("vm error: {0}")]
    VM(#[from] VMError),
}
