use crate::{expr::EXPR_START, util::parse_delimited, Error, Parse, Parser};
use cranelift_entity::EntityList;
use unnamed_ast::{
    stmt::{Alternate2, Block, ReturnStmt, WhileStmt},
    AstCtx, Expr, Ident, IfStmt, Stmt, VarStmt,
};
use unnamed_common::Spanned;
use unnamed_lexer::TokenKind;

impl<'s> Parse<'s> for Stmt {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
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
                let expr = ctx.exprs.push(expr);

                (Stmt::Expr(expr), true)
            }
        };

        if semicolon {
            parser.consume(&[TokenKind::Semicolon])?;
        }

        Ok(stmt)
    }
}

impl<'s> Parse<'s> for Block {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        let (stmts, span) = parse_delimited(
            parser,
            TokenKind::LeftBrace,
            TokenKind::RightBrace,
            |parser| {
                let mut stmts = EntityList::new();
                while !parser.is_eof() && !parser.test(&[TokenKind::RightBrace]) {
                    let stmt = Stmt::parse(parser, ctx)?;
                    let stmt = ctx.stmts.push(stmt);

                    stmts.push(stmt, &mut ctx.stmts.list_pool);
                }

                Ok(stmts)
            },
        )?;

        Ok(Block { stmts, span })
    }
}

impl<'s> Parse<'s> for IfStmt {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        parser.consume(&[TokenKind::IfKw])?;

        let (test, ..) = parse_delimited(
            parser,
            TokenKind::LeftParen,
            TokenKind::RightParen,
            |parser| Expr::parse(parser, ctx),
        )?;
        let test = ctx.exprs.push(test);

        let consequent = Block::parse(parser, ctx)?;

        let alternate = if parser.test_consume(&[TokenKind::ElseKw]) {
            Some(Alternate2::parse(parser, ctx)?)
        } else {
            None
        };

        Ok(IfStmt {
            test,
            consequent,
            alternate,
        })
    }
}

impl<'s> Parse<'s> for Alternate2 {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        if parser.test(&[TokenKind::IfKw]) {
            let stmt = IfStmt::parse(parser, ctx)?;
            let stmt = ctx.stmts.push(Stmt::If(stmt));

            Ok(Alternate2::If(stmt))
        } else {
            let block = Block::parse(parser, ctx)?;

            Ok(Alternate2::Block(block))
        }
    }
}

impl<'s> Parse<'s> for VarStmt {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        parser.consume(&[TokenKind::VarKw])?;
        let name = Ident::parse(parser, ctx)?;

        parser.consume(&[TokenKind::Asgmt])?;
        let init_expr = Expr::parse(parser, ctx)?;

        Ok(VarStmt {
            name,
            init: ctx.exprs.push(init_expr),
        })
    }
}

impl<'s> Parse<'s> for WhileStmt {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        parser.consume(&[TokenKind::WhileKw])?;

        let (test_expr, _) = parse_delimited(
            parser,
            TokenKind::LeftParen,
            TokenKind::RightParen,
            |parser| Expr::parse(parser, ctx),
        )?;
        let body = Block::parse(parser, ctx)?;

        Ok(WhileStmt {
            test: ctx.exprs.push(test_expr),
            body: body,
        })
    }
}

impl<'s> Parse<'s> for ReturnStmt {
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        let return_kw = parser.consume(&[TokenKind::ReturnKw])?;

        if parser.test(EXPR_START) {
            let expr = Expr::parse(parser, ctx)?;

            Ok(ReturnStmt {
                span: return_kw.span + expr.span(&ctx),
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
