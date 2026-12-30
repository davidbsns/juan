use juan_compiler::error::CompilerError;
use juan_diagnostics::{error::SpannedError, render::render};
use juan_lexer::error::LexerError;
use juan_parser::error::ParserError;
use juan_sema::error::SemaError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DevError {
    #[error(transparent)]
    Lexer(#[from] SpannedError<LexerError>),
    #[error(transparent)]
    Parser(#[from] SpannedError<ParserError>),
    #[error(transparent)]
    Sema(#[from] SpannedError<SemaError>),
    #[error(transparent)]
    Compiler(#[from] SpannedError<CompilerError>),
    #[error("invalid byte range, expected a start and length within the file on UTF-8 boundaries")]
    InvalidSpan,
    #[error("invalid instruction in {function} at byte {offset}")]
    Instruction { function: String, offset: usize },
}

impl DevError {
    pub fn report(self, file: &str, input: &str) {
        let diagnostic = match self {
            Self::Lexer(err) => err.into_diagnostic(),
            Self::Parser(err) => err.into_diagnostic(),
            Self::Sema(err) => err.into_diagnostic(),
            Self::Compiler(err) => err.into_diagnostic(),
            other => return eprintln!("{file}: {other}"),
        };
        render(&diagnostic, file, input);
    }
}
