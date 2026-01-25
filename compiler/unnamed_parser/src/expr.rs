use smallvec::SmallVec;
use tracing::instrument;
use unnamed_ast::{
    expr::{AsgmtExpr, BinExpr, CallExpr},
    AstCtx, BinOp, Expr,
};
use unnamed_common::Spanned;
use unnamed_lexer::{Token, TokenKind};

use crate::{util::parse_delimited, Error, ErrorKind, Parse, Parser};

pub const EXPR_START: &[TokenKind] = &[
    TokenKind::Int,
    TokenKind::Str,
    TokenKind::Ident,
    TokenKind::LeftParen,
];

impl<'s> Parse<'s> for Expr<'s> {
    #[instrument(name = "parse_expr", skip_all)]
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        parse_assignment(parser, ctx)
    }
}

macro_rules! binop {
    (
        $name:ident, $next:ident,
        [$($token_op:ident),* $(,)?]
    ) => {
        pub fn $name<'s, T>(
            parser: &mut Parser<'s, T>,
            ctx: &mut AstCtx<'s>,
        ) -> Result<Expr<'s>, Error>
        where
            T: Iterator<Item = Token<'s>>,
        {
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
                    span: lhs.span() + rhs.span(),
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

pub fn parse_assignment<'s, T>(
    parser: &mut Parser<'s, T>,
    ctx: &mut AstCtx<'s>,
) -> Result<Expr<'s>, Error>
where
    T: Iterator<Item = Token<'s>>,
{
    let mut lhs = parse_logical_or(parser, ctx)?;

    while parser.test(&[TokenKind::Asgmt]) {
        parser.next()?;
        let rhs = parse_assignment(parser, ctx)?;

        let Expr::Ident(var, ..) = lhs else {
            return Err(Error::new(lhs.span(), ErrorKind::InvalidAssignment));
        };

        lhs = Expr::Asgmt(AsgmtExpr {
            span: lhs.span() + rhs.span(),
            var,
            value: ctx.exprs.push(rhs),
        });
    }

    Ok(lhs)
}

pub fn parse_primary<'s, T>(
    parser: &mut Parser<'s, T>,
    ctx: &mut AstCtx<'s>,
) -> Result<Expr<'s>, Error>
where
    T: Iterator<Item = Token<'s>>,
{
    let token = parser.consume(&[
        TokenKind::Int,
        TokenKind::Str,
        TokenKind::Ident,
        TokenKind::LeftParen,
    ])?;
    let span = token.span;

    Ok(match token.kind {
        TokenKind::Int => {
            let value = token.number();
            Expr::Int(value, span)
        }
        TokenKind::Str => {
            let value = token.string();
            Expr::Str(value, span)
        }
        TokenKind::Ident => {
            if parser.test(&[TokenKind::LeftParen]) {
                let expr = parse_call_expr(token, parser, ctx)?;
                Expr::Call(expr)
            } else {
                Expr::Ident(token.slice, span)
            }
        }
        _ => unreachable!(),
    })
}

#[instrument(
    skip(parser, ctx),
    fields(name = %name)
)]
pub fn parse_call_expr<'s, T>(
    Token {
        slice: name,
        span: name_span,
        ..
    }: Token<'s>,
    parser: &mut Parser<'s, T>,
    ctx: &mut AstCtx<'s>,
) -> Result<CallExpr<'s>, Error>
where
    T: Iterator<Item = Token<'s>>,
{
    let (args, args_span) = parse_delimited(
        parser,
        TokenKind::LeftParen,
        TokenKind::RightParen,
        |parser| {
            let mut args = SmallVec::new();

            while !parser.is_eof() && !parser.test(&[TokenKind::Comma]) {
                let expr = Expr::parse(parser, ctx)?;
                let expr = ctx.exprs.push(expr);
                args.push(expr);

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
        span: name_span + args_span,
    })
}
