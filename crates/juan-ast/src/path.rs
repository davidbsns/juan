use juan_span::{Ident, Interner, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    pub segments: Vec<Ident>,
    pub span: Span,
}

impl Path {
    pub fn to_dotted_format(&self, interner: &Interner) -> String {
        self.segments
            .iter()
            .map(|segment| interner.resolve(segment.symbol))
            .collect::<Vec<_>>()
            .join(".")
    }
}
