use cranelift_entity::EntityList;
use tracing::{debug, field::debug, instrument};
use unnamed_ast::{Arg, AstCtx, BlockExpr, Field, FnItem, Ident, Item, StructItem, Ty};
use unnamed_lexer::TokenKind;

use crate::{parse_delimited, Error, Parse, Parser};

impl<'s> Parse<'s> for Item {
    #[instrument(name = "parse_item", level = "debug", skip_all)]
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        let token = parser.consume(&[TokenKind::FnKw, TokenKind::StructKw])?;

        match token.kind {
            TokenKind::FnKw => {
                debug!("found fn keyword, parsing fn item");
                let fn_item = FnItem::parse(parser, ctx)?;
                Ok(Item::Fn(fn_item))
            }
            TokenKind::StructKw => {
                debug("found struct keyword, parsing struct item");
                let struct_item = StructItem::parse(parser, ctx)?;
                Ok(Item::Struct(struct_item))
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

impl<'s> Parse<'s> for StructItem {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        let name = Ident::parse(parser, ctx)?;

        let (fields, _) = parse_delimited(
            parser,
            TokenKind::LeftBrace,
            TokenKind::RightBrace,
            |parser| {
                let mut fields = EntityList::new();

                while !parser.is_eof() && !parser.test(&[TokenKind::Comma]) {
                    let field = Field::parse(parser, ctx)?;
                    let field = ctx.fields.push(field);
                    fields.push(field, &mut ctx.fields.list_pool);

                    if parser.test_consume(&[TokenKind::Comma]) {
                        if parser.test(&[TokenKind::RightBrace]) {
                            break;
                        }
                    } else {
                        break;
                    }
                }

                Ok(fields)
            },
        )?;

        Ok(Self { name, fields })
    }
}

impl<'s> Parse<'s> for Field {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        let name = Ident::parse(parser, ctx)?;
        parser.consume(&[TokenKind::Colon])?;
        let ty = Ty::parse(parser, ctx)?;
        let ty = ctx.types.push(ty);

        Ok(Self { name, ty })
    }
}
