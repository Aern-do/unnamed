use std::{
    borrow::Cow,
    io::{self, Write},
};

use owo_colors::OwoColorize;
use unnamed_common::Span;
use unnamed_tree::Tree;

pub mod ast;
pub mod ir;
pub mod theme;
pub use theme::*;

#[derive(Debug, Clone)]
pub struct Node {
    name: Cow<'static, str>,
    children: Vec<Children>,
    span: Option<Span>,
}

#[derive(Debug, Clone)]
pub struct Children {
    name: Option<String>,
    node: Node,
}

impl Children {
    pub fn new(node: Node) -> Self {
        Self { name: None, node }
    }

    pub fn field(name: String, node: Node) -> Self {
        Self {
            name: Some(name),
            node,
        }
    }
}

impl Node {
    pub fn new<N: ToString>(name: N, span: Span) -> Self {
        Self {
            name: Cow::Owned(name.to_string()),
            children: Vec::new(),
            span: Some(span),
        }
    }

    pub fn new_empty<N: ToString>(name: N) -> Self {
        Self {
            name: Cow::Owned(name.to_string()),
            children: Vec::new(),
            span: None,
        }
    }

    pub const fn new_static(name: &'static str, span: Span) -> Self {
        Self {
            name: Cow::Borrowed(name),
            children: Vec::new(),
            span: Some(span),
        }
    }

    pub const fn empty() -> Self {
        Self {
            name: Cow::Borrowed(""),
            children: Vec::new(),
            span: None,
        }
    }

    pub fn field<N: ToString>(mut self, name: N, node: Node) -> Self {
        self.children.push(Children::field(name.to_string(), node));
        self
    }

    pub fn children(mut self, node: Node) -> Self {
        self.children.push(Children::new(node));
        self
    }

    pub fn print<W: Write>(self, tree: &mut Tree<W>, theme: Theme) -> io::Result<()> {
        Self::print_children(&Children::new(self), tree, theme, true)
    }

    fn print_children<W: Write>(
        children: &Children,
        tree: &mut Tree<W>,
        theme: Theme,
        is_last: bool,
    ) -> io::Result<()> {
        tree.open(is_last)?;

        if let Some(name) = &children.name {
            write!(
                tree.writer,
                "{name}{colon} ",
                name = name.style(theme.field),
                colon = ":".style(theme.punctuation)
            )?;
        }

        let node = &children.node;
        if let Some(span) = node.span {
            writeln!(
                tree.writer,
                "{name} {separator} {span}",
                name = node.name.style(theme.node),
                separator = "@".style(theme.punctuation),
                span = span.style(theme.punctuation)
            )?;
        } else {
            writeln!(tree.writer, "{name}", name = node.name.style(theme.node))?;
        }

        for (idx, child) in node.children.iter().enumerate() {
            Self::print_children(child, tree, theme, idx + 1 == node.children.len())?;
        }

        tree.close();
        Ok(())
    }
}
