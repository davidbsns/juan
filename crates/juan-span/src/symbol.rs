use lasso::{Rodeo, Spur};

use crate::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Symbol(Spur);

#[derive(Debug, Default)]
pub struct Interner {
    inner: Rodeo,
}

impl Interner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn intern(&mut self, text: &str) -> Symbol {
        Symbol(self.inner.get_or_intern(text))
    }

    pub fn intern_static(&mut self, text: &'static str) -> Symbol {
        Symbol(self.inner.get_or_intern_static(text))
    }

    pub fn resolve(&self, symbol: Symbol) -> &str {
        self.inner.resolve(&symbol.0)
    }

    pub fn get(&self, text: &str) -> Option<Symbol> {
        self.inner.get(text).map(Symbol)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ident {
    pub symbol: Symbol,
    pub span: Span,
}

impl Ident {
    pub const fn new(symbol: Symbol, span: Span) -> Self {
        Self { symbol, span }
    }
}
