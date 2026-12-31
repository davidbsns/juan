use juan_span::Span;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct TypeRef {
    pub name: Span,
}
