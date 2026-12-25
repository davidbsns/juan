use juan_span::Span;

use crate::render::{Diagnostic, IntoDiagnostic};

#[derive(Debug, thiserror::Error)]
#[error("{kind}")]
pub struct SpannedError<E> {
    pub kind: E,
    pub span: Span,
}

impl<E: IntoDiagnostic> SpannedError<E> {
    pub fn into_diagnostic(self) -> Diagnostic {
        self.kind.into_diagnostic(self.span)
    }
}

impl<E> SpannedError<E> {
    pub fn map<F>(self, f: impl FnOnce(E) -> F) -> SpannedError<F> {
        SpannedError {
            kind: f(self.kind),
            span: self.span,
        }
    }
}
