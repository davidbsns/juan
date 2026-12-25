use juan_diagnostics::{
    error::SpannedError,
    render::{Diagnostic, IntoDiagnostic},
};
use juan_span::Span;
use thiserror::Error;

pub type CompileResult<T> = Result<T, SpannedError<CompilerError>>;

#[derive(Debug, Error)]
pub enum CompilerError {
    #[error("duplicate parameter name: {0}")]
    DuplicateParameterName(String),

    #[error("duplicate function name: {0}")]
    DuplicateFunctionName(String),

    #[error("duplicate variable name in scope: {0}")]
    DuplicateVariableName(String),

    #[error("undefined variable: {0}")]
    UndefinedVariable(String),

    #[error("unknown function: {0}")]
    UnknownFunction(String),

    #[error("invalid call target")]
    InvalidCallee,

    #[error("function {name}: expected {expected} arguments, got {actual}")]
    ArgumentCountMismatch {
        name: String,
        expected: u32,
        actual: u32,
    },

    #[error("unknown type: {0}")]
    UnknownType(String),
}

impl IntoDiagnostic for CompilerError {
    fn into_diagnostic(self, span: Span) -> juan_diagnostics::render::Diagnostic {
        let msg = self.to_string();

        match self {
            Self::DuplicateParameterName(name) => Diagnostic::error(span, msg).code("E0201").label(
                span,
                &format!("parameter `{name}` is already declared in this signature"),
            ),

            Self::DuplicateFunctionName(name) => Diagnostic::error(span, msg).code("E0202").label(
                span,
                &format!("function `{name}` is already defined in this module"),
            ),

            Self::DuplicateVariableName(name) => Diagnostic::error(span, msg)
                .code("E0203")
                .label(span, &format!("`{name}` already exists in this scope"))
                .help("Rename the binding or move it to a new block."),

            Self::UndefinedVariable(name) => Diagnostic::error(span, msg)
                .code("E0204")
                .label(span, &format!("no variable named `{name}` in scope")),

            Self::UnknownFunction(name) => Diagnostic::error(span, msg)
                .code("E0205")
                .label(span, &format!("no function named `{name}` in this module")),

            Self::InvalidCallee => Diagnostic::error(span, msg)
                .code("E0206")
                .label(span, "expected a function identifier")
                .help("Only direct function calls are supported here."),

            Self::ArgumentCountMismatch {
                name,
                expected,
                actual,
            } => Diagnostic::error(span, msg).code("E0207").label(
                span,
                &format!("`{name}` takes {expected} arguments, not {actual}"),
            ),

            Self::UnknownType(ty) => Diagnostic::error(span, msg)
                .code("E0208")
                .label(span, &format!("unrecognized type `{ty}`"))
                .help("Use a supported type such as `i32` or `bool`."),
        }
    }
}
