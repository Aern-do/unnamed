use tracing::instrument;
use unnamed_common::Span;
use unnamed_lexer::TokenKind;

use crate::{Error, ErrorKind, Parser};

#[instrument(skip(parser, parse))]
pub fn parse_delimited<'s, F, T>(
    parser: &mut Parser<'s>,
    open_delimiter: TokenKind,
    close_delimiter: TokenKind,
    parse: F,
) -> Result<(T, Span), Error>
where
    F: FnOnce(&mut Parser<'s>) -> Result<T, Error>,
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
