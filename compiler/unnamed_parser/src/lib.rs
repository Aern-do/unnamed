pub mod error;
pub mod expr;
pub mod item;
pub mod stmt;
pub mod ty;
pub mod util;

pub use error::{Error, ErrorKind};
use smallvec::SmallVec;
use tracing::trace;
use std::iter::Peekable;
use unnamed_ast::{AstCtx, Ident};
use unnamed_lexer::{Token, TokenKind};

pub use util::*;

#[derive(Debug, Clone)]
pub struct Parser<'s, T>
where
    T: Iterator<Item = Token<'s>>,
{
    tokens: Peekable<T>,
}

impl<'s, T> Parser<'s, T>
where
    T: Iterator<Item = Token<'s>>,
{
    pub fn new(tokens: T) -> Self {
        Self {
            tokens: tokens.peekable(),
        }
    }

    pub fn next(&mut self) -> Result<Token<'s>, Error> {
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
            let token = self.next().expect("empty token stream");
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
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>;
}

impl<'s> Parse<'s> for Ident<'s> {
    fn parse<T>(parser: &mut Parser<'s, T>, _ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        let token = parser.consume(&[TokenKind::Ident])?;

        Ok(Ident {
            ident: token.slice,
            span: token.span,
        })
    }
}
