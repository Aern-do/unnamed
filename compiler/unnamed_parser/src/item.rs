use tracing::{debug, instrument};
use unnamed_ast::{Arg, AstCtx, Block, FnItem, Ident, Item, Type};
use unnamed_lexer::{Token, TokenKind};

use crate::{parse_delimited, parse_separated0, Error, Parse, Parser};

impl<'s> Parse<'s> for Item<'s> {
    #[instrument(name = "parse_item", level = "debug", skip_all)]
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        let token = parser.consume(&[TokenKind::FnKw])?;

        match token.kind {
            TokenKind::FnKw => {
                debug!("found fn keyword, parsing fn item");
                let fn_item = FnItem::parse(parser, ctx)?;
                Ok(Item::Fn(fn_item))
            }
            _ => unreachable!(),
        }
    }
}

impl<'s> Parse<'s> for FnItem<'s> {
    #[instrument(name = "parse_fn_item", level = "debug", skip_all)]
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        let name = Ident::parse(parser, ctx)?;
        debug!("parsing arguments");
        let ((args, _), _) = parse_delimited(
            parser,
            TokenKind::LeftParen,
            TokenKind::RightParen,
            |parser| {
                Ok(parse_separated0(parser, TokenKind::Comma, |parser| {
                    Arg::parse(parser, ctx)
                })?)
            },
        )?;

        debug!("parsing return type");
        parser.consume(&[TokenKind::Colon])?;
        let ret_ty = Type::parse(parser, ctx)?;

        debug!("parsing body");
        let block = Block::parse(parser, ctx)?;

        Ok(Self {
            name,
            args,
            ret_ty,
            block,
        })
    }
}

impl<'s> Parse<'s> for Arg<'s> {
    #[instrument(name = "parse_arg", level = "debug", skip_all)]
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        let name = Ident::parse(parser, ctx)?;
        parser.consume(&[TokenKind::Colon])?;
        let ty = Type::parse(parser, ctx)?;

        Ok(Arg { name, ty })
    }
}
