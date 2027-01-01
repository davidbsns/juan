use std::ops::Range;

#[derive(Debug, Clone, Copy, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct Span {
    start: u32,
    len: u32,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        let len = end.saturating_sub(start);

        let len = len as u32;
        let start = start as u32;

        Self { start, len }
    }

    pub fn start(&self) -> usize {
        self.start as usize
    }

    pub fn len(&self) -> usize {
        self.len as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn end(&self) -> usize {
        self.start as usize + self.len as usize
    }

    pub fn range(&self) -> Range<usize> {
        self.start()..self.end()
    }

    pub fn text<'a>(&self, src: &'a str) -> &'a str {
        &src[self.range()]
    }

    pub fn merge(self, other: Self) -> Self {
        Self::new(self.start().min(other.start()), self.end().max(other.end()))
    }

    pub fn to(self, other: Self) -> Self {
        Self::new(self.start(), other.end())
    }
}
