use juan_diagnostics::{
    error::SpannedError,
    render::{Diagnostic, IntoDiagnostic},
};
use juan_span::Span;
use thiserror::Error;

pub type LexerResult<T> = Result<T, SpannedError<LexerError>>;

#[derive(Debug, Error)]
pub enum LexerError {
    #[error("invalid character")]
    InvalidCharacter,

    #[error("unterminated string")]
    UnterminatedString,

    #[error("invalid escape sequence")]
    InvalidEscapeSequence,
}

impl IntoDiagnostic for LexerError {
    fn into_diagnostic(self, span: Span) -> Diagnostic {
        match self {
            Self::InvalidCharacter => Diagnostic::error(span, self.to_string())
                .code("E0001")
                .label(span, "Unexpected character"),
            Self::UnterminatedString => Diagnostic::error(span, self.to_string())
                .code("E0002")
                .label(span, "String starts here")
                .help("Add a closing double quote."),
            Self::InvalidEscapeSequence => Diagnostic::error(span, self.to_string())
                .code("E0003")
                .label(span, "Invalid escape sequence")
                .help("Use a valid escape like \\n, \\t, \\r, \\\\, or \\\".")
                .note("Escape sequences are only recognized inside string literals."),
        }
    }
}
