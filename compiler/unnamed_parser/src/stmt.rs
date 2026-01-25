use crate::{expr::EXPR_START, util::parse_delimited, Error, Parse, Parser};
use smallvec::SmallVec;
use unnamed_ast::{
    stmt::{Alternate, Block, ReturnStmt, WhileStmt},
    AlternateKind, AstCtx, Expr, IfStmt, Stmt, VarStmt,
};
use unnamed_common::Spanned;
use unnamed_lexer::{Token, TokenKind};

impl<'s> Parse<'s> for Stmt<'s> {
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        let token = parser.peek()?;

        let (stmt, semicolon) = match token.kind {
            TokenKind::VarKw => {
                let stmt = VarStmt::parse(parser, ctx)?;
                (Stmt::Var(stmt), true)
            }
            TokenKind::IfKw => {
                let stmt = IfStmt::parse(parser, ctx)?;
                (Stmt::If(stmt), false)
            }
            TokenKind::WhileKw => {
                let stmt = WhileStmt::parse(parser, ctx)?;
                (Stmt::While(stmt), false)
            }
            TokenKind::ReturnKw => {
                let stmt = ReturnStmt::parse(parser, ctx)?;
                (Stmt::Return(stmt), true)
            }
            _ => {
                let expr = Expr::parse(parser, ctx)?;
                let expr_span = expr.span();

                let expr = ctx.exprs.push(expr);

                (Stmt::Expr(expr, expr_span), true)
            }
        };

        if semicolon {
            parser.consume(&[TokenKind::Semicolon])?;
        }

        Ok(stmt)
    }
}

impl<'s> Parse<'s> for Block {
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        let (stmts, span) = parse_delimited(
            parser,
            TokenKind::LeftBrace,
            TokenKind::RightBrace,
            |parser| {
                let mut stmts = SmallVec::new();
                while !parser.is_eof() && !parser.test(&[TokenKind::RightBrace]) {
                    let stmt = Stmt::parse(parser, ctx)?;

                    let stmt = ctx.stmts.push(stmt);

                    stmts.push(stmt);
                }

                Ok(stmts)
            },
        )?;

        Ok(Block { stmts, span })
    }
}

impl<'s> Parse<'s> for IfStmt {
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        let Token {
            span: if_kw_span, ..
        } = parser.consume(&[TokenKind::IfKw])?;

        let (test, ..) = parse_delimited(
            parser,
            TokenKind::LeftParen,
            TokenKind::RightParen,
            |parser| Expr::parse(parser, ctx),
        )?;
        let test = ctx.exprs.push(test);

        let consequent = Block::parse(parser, ctx)?;

        let alternate = if parser.test_consume(&[TokenKind::ElseKw]) {
            Some(Alternate::parse(parser, ctx)?)
        } else {
            None
        };

        let mut span = if_kw_span + consequent.span;
        if let Some(alternate) = &alternate {
            span += alternate.span;
        }

        Ok(IfStmt {
            test,
            consequent,
            alternate,
            span,
        })
    }
}

impl<'s> Parse<'s> for Alternate {
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        if parser.test(&[TokenKind::IfKw]) {
            let stmt = IfStmt::parse(parser, ctx)?;

            Ok(Alternate {
                span: stmt.span,
                kind: AlternateKind::If(ctx.stmts.push(Stmt::If(stmt))),
            })
        } else {
            let block = Block::parse(parser, ctx)?;

            Ok(Alternate {
                span: block.span,
                kind: AlternateKind::Block(block),
            })
        }
    }
}

impl<'s> Parse<'s> for VarStmt<'s> {
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        let var_kw = parser.consume(&[TokenKind::VarKw])?;
        let name = parser.consume(&[TokenKind::Ident])?;

        parser.consume(&[TokenKind::Asgmt])?;
        let init_expr = Expr::parse(parser, ctx)?;

        Ok(VarStmt {
            span: var_kw.span + init_expr.span(),
            name: name.slice,
            init: ctx.exprs.push(init_expr),
        })
    }
}

impl<'s> Parse<'s> for WhileStmt {
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        let while_kw = parser.consume(&[TokenKind::WhileKw])?;

        let (test_expr, text_expr_span) = parse_delimited(
            parser,
            TokenKind::LeftParen,
            TokenKind::RightParen,
            |parser| Expr::parse(parser, ctx),
        )?;
        let body = Block::parse(parser, ctx)?;

        Ok(WhileStmt {
            span: while_kw.span + text_expr_span,
            test: ctx.exprs.push(test_expr),
            body: body,
        })
    }
}

impl<'s> Parse<'s> for ReturnStmt {
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        let return_kw = parser.consume(&[TokenKind::ReturnKw])?;

        if parser.test(EXPR_START) {
            let expr = Expr::parse(parser, ctx)?;

            Ok(ReturnStmt {
                span: return_kw.span + expr.span(),
                value: Some(ctx.exprs.push(expr)),
            })
        } else {
            Ok(ReturnStmt {
                value: None,
                span: return_kw.span,
            })
        }
    }
}
