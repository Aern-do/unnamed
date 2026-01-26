use cranelift_entity::EntityList;
use tracing::{debug, instrument};
use unnamed_ast::{Arg, AstCtx, BlockExpr, FnItem, Ident, Item, Ty};
use unnamed_lexer::TokenKind;

use crate::{parse_delimited, Error, Parse, Parser};

impl<'s> Parse<'s> for Item {
    #[instrument(name = "parse_item", level = "debug", skip_all)]
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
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

impl<'s> Parse<'s> for FnItem {
    #[instrument(name = "parse_fn_item", level = "debug", skip_all)]
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        let name = Ident::parse(parser, ctx)?;
        debug!("parsing arguments");
        let (args, _) = parse_delimited(
            parser,
            TokenKind::LeftParen,
            TokenKind::RightParen,
            |parser| {
                let mut args = EntityList::new();

                while !parser.is_eof() && !parser.test(&[TokenKind::Comma]) {
                    let arg = Arg::parse(parser, ctx)?;
                    let arg = ctx.args.push(arg);
                    args.push(arg, &mut ctx.args.list_pool);

                    if !parser.test_consume(&[TokenKind::Comma]) {
                        break;
                    }
                }

                Ok(args)
            },
        )?;

        debug!("parsing return type");
        parser.consume(&[TokenKind::Colon])?;
        let ret_ty = Ty::parse(parser, ctx)?;

        debug!("parsing body");
        let block = BlockExpr::parse(parser, ctx)?;

        Ok(Self {
            name,
            args,
            ret_ty,
            block,
        })
    }
}

impl<'s> Parse<'s> for Arg {
    #[instrument(name = "parse_arg", level = "debug", skip_all)]
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        let name = Ident::parse(parser, ctx)?;
        parser.consume(&[TokenKind::Colon])?;
        let ty = Ty::parse(parser, ctx)?;

        Ok(Arg { name, ty })
    }
}
