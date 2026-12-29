use juan_diagnostics::error::SpannedError;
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

    #[error("vm error: {0}")]
    VM(#[from] VMError),
}
