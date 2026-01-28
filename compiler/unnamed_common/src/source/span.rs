use crate::SourceIdx;
use ariadne::Span as AriadneSpan;
use std::{
    fmt::{Display, Formatter, Result},
    ops::{Add, AddAssign},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub source: SourceIdx,
}

impl Span {
    pub const DUMMY: Span = Span::new(0, 0, SourceIdx::DUMMY);

    pub const fn new(start: usize, end: usize, source: SourceIdx) -> Self {
        Self { start, end, source }
    }

    pub fn len(&self) -> usize {
        self.end - self.start
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn shrink(mut self, bytes: usize) -> Self {
        self.start += bytes;
        self.end -= bytes;

        self
    }

    pub fn join(mut self, rhs: Span) -> Self {
        self.start = self.start.min(rhs.start);
        self.end = self.end.max(rhs.end);

        self
    }
}

impl AriadneSpan for Span {
    type SourceId = SourceIdx;

    fn source(&self) -> &Self::SourceId {
        &self.source
    }

    fn start(&self) -> usize {
        self.start
    }

    fn end(&self) -> usize {
        self.end
    }
}

impl Display for Span {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        if *self == Span::DUMMY {
            return write!(f, "-");
        }

        write!(f, "{}:{}", self.start, self.end)
    }
}

impl Add for Span {
    type Output = Span;

    fn add(self, rhs: Self) -> Self::Output {
        self.join(rhs)
    }
}

impl Add<Option<Span>> for Span {
    type Output = Span;

    fn add(self, rhs: Option<Span>) -> Self::Output {
        if let Some(rhs) = rhs {
            self + rhs
        } else {
            self
        }
    }
}

impl AddAssign for Span {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs
    }
}
