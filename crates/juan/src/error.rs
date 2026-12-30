use juan_compiler::error::CompilerError;
use juan_diagnostics::{error::SpannedError, render::Diagnostic};
use juan_parser::error::ParserError;
use juan_sema::error::SemaError;
use juan_vm::error::VMError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum JuanError {
    #[error("parser error: {0}")]
    Parser(#[from] SpannedError<ParserError>),

    #[error("sema error: {0}")]
    Sema(#[from] SpannedError<SemaError>),

    #[error("compiler error: {0}")]
    Compiler(#[from] SpannedError<CompilerError>),

    #[error("vm error: {0}")]
    VM(#[from] VMError),
}

impl JuanError {
    pub fn into_diagnostic(self) -> Result<Diagnostic, Self> {
        match self {
            Self::Parser(err) => Ok(err.into_diagnostic()),
            Self::Sema(err) => Ok(err.into_diagnostic()),
            Self::Compiler(err) => Ok(err.into_diagnostic()),
            err @ Self::VM(_) => Err(err),
        }
    }
}
