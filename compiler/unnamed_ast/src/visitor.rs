use unnamed_common::Span;

use crate::{
    AstCtx, Block, Expr, ExprIdx, FnItem, IfStmt, Item, Stmt, StmtIdx, Type, VarStmt, expr::{AsgmtExpr, BinExpr, CallExpr}, stmt::{ReturnStmt, WhileStmt}
};

pub trait Visitor<'a, 's> {
    type Return;

    fn visit_expr(&mut self, expr_idx: ExprIdx, ctx: &'a AstCtx<'s>) -> Self::Return {
        let expr = &ctx.exprs[expr_idx];
        match expr {
            Expr::Ident(name, span) => self.visit_ident(name, *span),
            Expr::Int(value, span) => self.visit_int(*value, *span),
            Expr::Str(value, span) => self.visit_str(value, *span),
            Expr::Bin(bin) => self.visit_bin(bin, ctx),
            Expr::Asgmt(asgmt) => self.visit_asgmt(asgmt, ctx),
            Expr::Call(call) => self.visit_call(call, ctx),
        }
    }

    fn visit_stmt(&mut self, stmt_idx: StmtIdx, ctx: &'a AstCtx<'s>) -> Self::Return {
        let stmt = &ctx.stmts[stmt_idx];

        match stmt {
            Stmt::If(stmt) => self.visit_if_stmt(stmt, ctx),
            Stmt::While(stmt) => self.visit_while_stmt(stmt, ctx),
            Stmt::Var(stmt) => self.visit_var_stmt(stmt, ctx),
            Stmt::Return(return_stmt) => self.visit_return_stmt(return_stmt, ctx),
            Stmt::Expr(expr_idx, _) => self.visit_expr(*expr_idx, ctx),
        }
    }

    fn visit_item(&mut self, item: &Item<'s>, ctx: &'a AstCtx<'s>) -> Self::Return {
        match item {
            Item::Fn(fn_item) => self.visit_fn_item(fn_item, ctx),
        }
    }

    fn visit_ident(&mut self, name: &'s str, span: Span) -> Self::Return;
    fn visit_int(&mut self, int: u64, span: Span) -> Self::Return;
    fn visit_str(&mut self, str: &str, span: Span) -> Self::Return;
    fn visit_ty(&mut self, ty: &Type) -> Self::Return;

    fn visit_bin(&mut self, expr: &BinExpr, ctx: &'a AstCtx<'s>) -> Self::Return;
    fn visit_asgmt(&mut self, expr: &AsgmtExpr<'s>, ctx: &'a AstCtx<'s>) -> Self::Return;
    fn visit_call(&mut self, expr: &CallExpr<'s>, ctx: &'a AstCtx<'s>) -> Self::Return;

    fn visit_block(&mut self, block: &Block, ctx: &'a AstCtx<'s>) -> Self::Return;
    fn visit_if_stmt(&mut self, stmt: &IfStmt, ctx: &'a AstCtx<'s>) -> Self::Return;
    fn visit_while_stmt(&mut self, stmt: &WhileStmt, ctx: &'a AstCtx<'s>) -> Self::Return;
    fn visit_var_stmt(&mut self, stmt: &VarStmt, ctx: &'a AstCtx<'s>) -> Self::Return;
    fn visit_return_stmt(&mut self, stmt: &ReturnStmt, ctx: &'a AstCtx<'s>) -> Self::Return;

    fn visit_fn_item(&mut self, item: &FnItem, ctx: &'a AstCtx<'s>) -> Self::Return;
}
