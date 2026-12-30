use juan_diagnostics::{
    error::SpannedError,
    render::{Diagnostic, IntoDiagnostic},
};
use juan_span::Span;
use juan_types::TypeKind;
use thiserror::Error;

pub type CompileResult<T> = Result<T, SpannedError<CompilerError>>;

#[derive(Debug, Error)]
pub enum CompilerError {
    #[error("the bytecode backend does not support `{0}`")]
    UnsupportedType(TypeKind),
}

impl IntoDiagnostic for CompilerError {
    fn into_diagnostic(self, span: Span) -> Diagnostic {
        match self {
            Self::UnsupportedType(_) => Diagnostic::error(span, self.to_string())
                .code("E0301")
                .label(span, "unsupported type"),
        }
    }
}
