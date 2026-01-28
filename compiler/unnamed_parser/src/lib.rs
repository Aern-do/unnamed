pub mod error;
pub mod expr;
pub mod item;
pub mod ty;
pub mod util;

use cranelift_entity::EntityList;
pub use error::{Error, ErrorKind};
use smallvec::SmallVec;
use std::{iter::Peekable, vec::IntoIter};
use tracing::trace;
use unnamed_ast::{AstCtx, Ident, Item, Program};
use unnamed_common::interner;
use unnamed_lexer::{Token, TokenKind};

pub use util::*;

#[derive(Debug, Clone)]
pub struct Parser<'s> {
    tokens: Peekable<IntoIter<Token<'s>>>,
}

impl<'s> Parser<'s> {
    pub fn new(tokens: Vec<Token<'s>>) -> Self {
        Self {
            tokens: tokens.into_iter().peekable(),
        }
    }

    pub fn next_token(&mut self) -> Result<Token<'s>, Error> {
        self.tokens.next().ok_or(Error::unexpected_eof())
    }

    pub fn peek(&mut self) -> Result<Token<'s>, Error> {
        self.tokens.peek().ok_or(Error::unexpected_eof()).cloned()
    }

    pub fn is_eof(&mut self) -> bool {
        self.tokens.peek().is_none()
    }

    pub fn consume(&mut self, expected: &[TokenKind]) -> Result<Token<'s>, Error> {
        trace!(expected = ?expected, "consuming token");
        match self.tokens.next() {
            Some(token) if expected.contains(&token.kind) => Ok(token),
            Some(token) => Err(Error::new(
                token.span,
                ErrorKind::UnexpectedToken {
                    expected: SmallVec::from(expected),
                    received: Some(token.kind),
                },
            )),
            None => Err(Error::dummy(ErrorKind::UnexpectedToken {
                expected: SmallVec::from(expected),
                received: None,
            })),
        }
    }

    pub fn test(&mut self, expected: &[TokenKind]) -> bool {
        if self.is_eof() {
            return false;
        }

        let token = self.peek().expect("unexpected eof");
        expected.contains(&token.kind)
    }

    pub fn try_consume(&mut self, expected: &[TokenKind]) -> Option<Token<'s>> {
        if self.test(expected) {
            let token = self.next_token().expect("empty token stream");
            Some(token)
        } else {
            None
        }
    }

    pub fn test_consume(&mut self, expected: &[TokenKind]) -> bool {
        self.try_consume(expected).is_some()
    }
}

pub trait Parse<'s>: Sized {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error>;
}

impl<'s> Parse<'s> for Ident {
    fn parse(parser: &mut Parser<'s>, _ctx: &mut AstCtx) -> Result<Self, Error> {
        let Token {
            slice: ident, span, ..
        } = parser.consume(&[TokenKind::Ident])?;
        let ident = interner::DEFAULT.insert(ident);

        Ok(Ident { ident, span })
    }
}

impl<'s> Parse<'s> for Program {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        let mut items = EntityList::new();

        while !parser.is_eof() {
            let item = Item::parse(parser, ctx)?;
            let item = ctx.items.push(item);

            items.push(item, &mut ctx.items.pool);
        }

        Ok(Program { items })
    }
}
