use tracing::instrument;
use unnamed_common::{Span, Spanned};
use unnamed_lexer::{Token, TokenKind};

use crate::{Error, ErrorKind, Parser};

#[instrument(skip(parser, parse))]
pub fn parse_delimited<'s, T, F, R>(
    parser: &mut Parser<'s, T>,
    open_delimiter: TokenKind,
    close_delimiter: TokenKind,
    parse: F,
) -> Result<(R, Span), Error>
where
    T: Iterator<Item = Token<'s>>,
    F: FnOnce(&mut Parser<'s, T>) -> Result<R, Error>,
{
    let open_token = parser.consume(&[open_delimiter])?;
    let result = parse(parser)?;

    let Some(close_token) = parser.try_consume(&[close_delimiter]) else {
        return Err(Error::new(
            open_token.span,
            ErrorKind::UnclosedDelemiter {
                open_delimiter,
                close_delimiter,
            },
        ));
    };

    let span = open_token.span + close_token.span;
    Ok((result, span))
}

#[instrument(skip(parser, parse))]
pub fn parse_separated1<'s, T, F, R>(
    parser: &mut Parser<'s, T>,
    separator: TokenKind,
    mut parse: F,
) -> Result<(Vec<R>, Span), Error>
where
    T: Iterator<Item = Token<'s>>,
    F: FnMut(&mut Parser<'s, T>) -> Result<R, Error>,
    R: Spanned,
{
    let first = parse(parser)?;
    let mut span = first.span();
    let mut items = vec![first];

    while let Some(sep) = parser.try_consume(&[separator]) {
        let item = parse(parser)?;
        span = span + sep.span + item.span();
        items.push(item);
    }

    Ok((items, span))
}

pub fn parse_separated0<'s, T, F, R>(
    parser: &mut Parser<'s, T>,
    separator: TokenKind,
    mut parse_item: F,
) -> Result<(Vec<R>, Span), Error>
where
    T: Iterator<Item = Token<'s>>,
    F: FnMut(&mut Parser<'s, T>) -> Result<R, Error>,
    R: Spanned,
{
    match parse_separated1(parser, separator, &mut parse_item) {
        Ok((items, span)) => Ok((items, span)),
        Err(_) => Ok((Vec::new(), Span::DUMMY)),
    }
}
