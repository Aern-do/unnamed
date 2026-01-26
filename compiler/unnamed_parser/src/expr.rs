use cranelift_entity::EntityList;
use tracing::{debug, instrument};
use unnamed_ast::{
    expr::{AsgmtExpr, BinExpr, CallExpr},
    Alternate, AstCtx, BinOp, BlockExpr, Expr, Ident, IfExpr, ReturnExpr, Ty, VarExpr, WhileExpr,
};
use unnamed_common::{interner, Spanned};
use unnamed_lexer::TokenKind;

use crate::{util::parse_delimited, Error, ErrorKind, Parse, Parser};

pub const EXPR_START: &[TokenKind] = &[
    TokenKind::Int,
    TokenKind::Str,
    TokenKind::Ident,
    TokenKind::LeftParen,
];

impl<'s> Parse<'s> for Expr {
    #[instrument(name = "parse_expr", skip_all)]
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        parse_assignment(parser, ctx)
    }
}

impl<'s> Parse<'s> for BlockExpr {
    #[instrument(name = "parse_block_expr", skip_all)]
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        let ((exprs, tail), span) = parse_delimited(
            parser,
            TokenKind::LeftBrace,
            TokenKind::RightBrace,
            |parser| {
                let mut exprs = EntityList::new();
                let mut tail = None;

                while !parser.test(&[TokenKind::RightBrace]) && !parser.is_eof() {
                    let expr = Expr::parse(parser, ctx)?;
                    let expr = ctx.exprs.push(expr);

                    if parser.test(&[TokenKind::RightBrace]) {
                        debug!("tail expression in the block found");
                        tail = Some(expr)
                    } else {
                        parser.consume(&[TokenKind::Semicolon])?;
                        exprs.push(expr, &mut ctx.exprs.list_pool);
                    }
                }

                Ok((exprs, tail))
            },
        )?;

        Ok(BlockExpr { exprs, tail, span })
    }
}

impl<'s> Parse<'s> for IfExpr {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        parser.consume(&[TokenKind::IfKw])?;

        let test = Expr::parse(parser, ctx)?;
        let test = ctx.exprs.push(test);
        let consequent = BlockExpr::parse(parser, ctx)?;

        let alternate = if parser.test_consume(&[TokenKind::ElseKw]) {
            Some(Alternate::parse(parser, ctx)?)
        } else {
            None
        };

        Ok(IfExpr {
            test,
            consequent,
            alternate,
        })
    }
}

impl<'s> Parse<'s> for Alternate {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        if parser.test(&[TokenKind::IfKw]) {
            let expr = IfExpr::parse(parser, ctx)?;
            let expr = ctx.exprs.push(Expr::If(expr));

            Ok(Alternate::If(expr))
        } else {
            let block = BlockExpr::parse(parser, ctx)?;

            Ok(Alternate::Block(block))
        }
    }
}

impl<'s> Parse<'s> for WhileExpr {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        parser.consume(&[TokenKind::WhileKw])?;

        let test = Expr::parse(parser, ctx)?;
        let test = ctx.exprs.push(test);

        let body = BlockExpr::parse(parser, ctx)?;

        Ok(WhileExpr { test, body })
    }
}

impl<'s> Parse<'s> for VarExpr {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        parser.consume(&[TokenKind::VarKw])?;

        let name = Ident::parse(parser, ctx)?;
        let ty = if parser.test_consume(&[TokenKind::Colon]) {
            let ty = Ty::parse(parser, ctx)?;
            let ty = ctx.types.push(ty);

            Some(ty)
        } else {
            None
        };

        parser.consume(&[TokenKind::Asgmt])?;

        let init = Expr::parse(parser, ctx)?;
        let init = ctx.exprs.push(init);

        Ok(VarExpr { name, ty, init })
    }
}

impl<'s> Parse<'s> for ReturnExpr {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        let kw_span = parser.consume(&[TokenKind::ReturnKw])?.span;

        let (value, value_span) = if parser.test(EXPR_START) {
            let value = Expr::parse(parser, ctx)?;
            let value_span = value.span(ctx);
            let value = ctx.exprs.push(value);

            (Some(value), Some(value_span))
        } else {
            (None, None)
        };

        Ok(ReturnExpr {
            value,
            span: kw_span + value_span,
        })
    }
}

macro_rules! binop {
    (
        $name:ident, $next:ident,
        [$($token_op:ident),* $(,)?]
    ) => {
        pub fn $name<'s>(
            parser: &mut Parser<'s>,
            ctx: &mut AstCtx,
        ) -> Result<Expr, Error> {
            let mut lhs = $next(parser, ctx)?;

            while parser.test(&[$(TokenKind::$token_op),*]) {
                let op = match parser.next()?.kind {
                    $(
                        TokenKind::$token_op => BinOp::$token_op,
                    )*
                    _ => unreachable!(),
                };
                let rhs = $next(parser, ctx)?;

                lhs = Expr::Bin(BinExpr {
                    span: lhs.span(&ctx) + rhs.span(&ctx),
                    lhs: ctx.exprs.push(lhs),
                    op,
                    rhs: ctx.exprs.push(rhs),
                });
            }

            Ok(lhs)
        }
    };
}

binop!(parse_logical_or, parse_logical_and, [Or]);
binop!(parse_logical_and, parse_bitwise, [And]);
binop!(
    parse_bitwise,
    parse_equality,
    [BitOr, BitAnd, BitXor, BitShl, BitShr]
);
binop!(parse_equality, parse_comparison, [Eq, Neq]);
binop!(parse_comparison, parse_additive, [Lt, LtEq, Gt, GtEq]);
binop!(parse_additive, parse_multiplicative, [Add, Sub]);
binop!(parse_multiplicative, parse_primary, [Mul, Div]);

pub fn parse_assignment<'s>(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Expr, Error> {
    let mut lhs = parse_logical_or(parser, ctx)?;

    while parser.test(&[TokenKind::Asgmt]) {
        parser.next()?;
        let rhs = parse_assignment(parser, ctx)?;

        let Expr::Ident(var, ..) = lhs else {
            return Err(Error::new(lhs.span(&ctx), ErrorKind::InvalidAssignment));
        };

        lhs = Expr::Asgmt(AsgmtExpr {
            span: lhs.span(&ctx) + rhs.span(&ctx),
            var,
            value: ctx.exprs.push(rhs),
        });
    }

    Ok(lhs)
}

pub fn parse_primary<'s>(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Expr, Error> {
    match parser.peek().map(|token| token.kind)? {
        TokenKind::Int => {
            let token = parser.consume(&[TokenKind::Int])?;
            Ok(Expr::Int(token.span, token.number()))
        }
        TokenKind::Str => {
            let token = parser.consume(&[TokenKind::Str])?;

            Ok(Expr::Str(
                token.span,
                interner::DEFAULT.insert(token.string()),
            ))
        }
        TokenKind::Ident => {
            let token = parser.consume(&[TokenKind::Ident])?;
            let ident = Ident {
                ident: interner::DEFAULT.insert(token.slice),
                span: token.span,
            };

            if parser.test(&[TokenKind::LeftParen]) {
                Ok(Expr::Call(parse_call_expr(ident, parser, ctx)?))
            } else {
                Ok(Expr::Ident(ident))
            }
        }
        TokenKind::LeftParen => {
            let (expr, _) = parse_delimited(
                parser,
                TokenKind::LeftParen,
                TokenKind::RightParen,
                |parser| Expr::parse(parser, ctx),
            )?;

            Ok(expr)
        }
        TokenKind::LeftBrace => {
            let block_expr = BlockExpr::parse(parser, ctx)?;
            Ok(Expr::Block(block_expr))
        }

        TokenKind::IfKw => {
            let if_expr = IfExpr::parse(parser, ctx)?;
            Ok(Expr::If(if_expr))
        }
        TokenKind::WhileKw => {
            let while_expr = WhileExpr::parse(parser, ctx)?;
            Ok(Expr::While(while_expr))
        }
        TokenKind::VarKw => {
            let var_expr = VarExpr::parse(parser, ctx)?;
            Ok(Expr::Var(var_expr))
        }
        TokenKind::ReturnKw => {
            let return_expr = ReturnExpr::parse(parser, ctx)?;
            Ok(Expr::Return(return_expr))
        }
        _ => {
            parser.consume(&[
                TokenKind::Int,
                TokenKind::Str,
                TokenKind::Ident,
                TokenKind::LeftParen,
            ])?;
            unreachable!()
        }
    }
}

#[instrument(skip(parser, ctx))]
pub fn parse_call_expr<'s>(
    name: Ident,
    parser: &mut Parser<'s>,
    ctx: &mut AstCtx,
) -> Result<CallExpr, Error> {
    let (args, args_span) = parse_delimited(
        parser,
        TokenKind::LeftParen,
        TokenKind::RightParen,
        |parser| {
            let mut args = EntityList::new();

            while !parser.is_eof() && !parser.test(&[TokenKind::Comma]) {
                let expr = Expr::parse(parser, ctx)?;
                let expr = ctx.exprs.push(expr);
                args.push(expr, &mut ctx.exprs.list_pool);

                if !parser.test_consume(&[TokenKind::Comma]) {
                    break;
                }
            }

            Ok(args)
        },
    )?;

    Ok(CallExpr {
        name,
        args,
        span: name.span(&()) + args_span,
    })
}
