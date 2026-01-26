use std::io::{Result, Write};

pub mod theme;
pub mod util;
use owo_colors::OwoColorize;
pub use theme::*;
pub use util::*;

#[derive(Debug)]
pub struct Tree<'w, W> {
    theme: Theme,
    indent: usize,
    branch_stack: Vec<bool>,

    pub writer: &'w mut W,
}

impl<'w, W> Tree<'w, W> {
    pub fn new(theme: Theme, indent: usize, writer: &'w mut W) -> Self {
        Self {
            theme,
            indent,
            branch_stack: Vec::new(),
            writer,
        }
    }
}

impl<'w, W: Write> Tree<'w, W> {
    pub fn open(&mut self, is_last: bool) -> Result<()> {
        self.prefix(is_last)?;
        self.branch_stack.push(is_last);
        Ok(())
    }

    pub fn node(&mut self, is_last: bool) -> Result<()> {
        self.prefix(is_last)?;

        Ok(())
    }

    pub fn close(&mut self) {
        self.branch_stack.pop();
    }

    fn prefix(&mut self, is_last: bool) -> Result<()> {
        if self.branch_stack.is_empty() {
            return Ok(());
        }

        for &is_last in self.branch_stack.iter().skip(1) {
            if is_last {
                write!(
                    self.writer,
                    "{indent}",
                    indent = Repeat::new(' ', self.indent)
                )?;
            } else {
                write!(
                    self.writer,
                    "{vertical}{indent}",
                    vertical = self.theme.vertical.style(self.theme.line),
                    indent = Repeat::new(' ', self.indent - 1)
                )?;
            }
        }

        if is_last {
            write!(
                self.writer,
                "{corner}{indent}",
                corner = self.theme.corner.style(self.theme.line),
                indent = Repeat::new(
                    self.theme.horizontal.style(self.theme.line),
                    self.indent - 1
                )
            )?;
        } else {
            write!(
                self.writer,
                "{tee}{indent}",
                tee = self.theme.tee.style(self.theme.line),
                indent = Repeat::new(
                    self.theme.horizontal.style(self.theme.line),
                    self.indent - 1
                )
            )?;
        }

        Ok(())
    }
}
