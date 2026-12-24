use juan_span::Span;

#[derive(Debug)]
pub struct SpannedError<E> {
    pub kind: E,
    pub span: Span,
}
