use std::{iter::Peekable, str::Chars};
use unnamed_common::{SourceIdx, Span};

use crate::Error;

#[derive(Debug, Clone)]
pub struct Cursor<'s> {
    source: &'s str,
    chars: Peekable<Chars<'s>>,

    source_idx: SourceIdx,
    current: usize,
    previous: usize,
}

impl<'s> Cursor<'s> {
    pub fn new(source: &'s str, source_idx: SourceIdx) -> Self {
        let chars = source.chars();

        Self {
            source,
            chars: chars.peekable(),
            source_idx,
            current: 0,
            previous: 0,
        }
    }

    pub fn next_char(&mut self) -> Result<char, Error> {
        let char = self.chars.next().ok_or(Error::unexpected_eof())?;
        self.current += char.len_utf8();

        Ok(char)
    }

    pub fn peek(&mut self) -> Result<char, Error> {
        self.chars.peek().ok_or(Error::unexpected_eof()).copied()
    }

    pub fn is_eof(&self) -> bool {
        self.current == self.source.len()
    }

    pub fn span(&self) -> Span {
        Span::new(self.previous, self.current, self.source_idx)
    }

    pub fn current_span(&mut self) -> Result<Span, Error> {
        if self.current == 0 {
            return Err(Error::unexpected_eof());
        }

        let current_char = self.peek()?;
        Ok(Span::new(
            self.current - current_char.len_utf8(),
            self.current,
            self.source_idx,
        ))
    }

    pub fn slice(&self) -> &'s str {
        &self.source[self.previous..self.current]
    }

    pub fn slice_at(&self, span: Span) -> &'s str {
        &self.source[span.start..span.end]
    }

    pub fn consume(&mut self) -> (&'s str, Span) {
        let slice = self.slice();
        let span = self.span();

        self.previous = self.current;

        (slice, span)
    }

    pub fn lookahead(&self, n: usize) -> Option<char> {
        let mut chars = self.source[self.current..].chars().peekable();
        for _ in 0..n {
            chars.next()?;
        }

        chars.peek().copied()
    }

    pub fn skip(&mut self, n: usize) -> Result<(), Error> {
        for _ in 0..n {
            self.next_char()?;
        }

        Ok(())
    }
}
