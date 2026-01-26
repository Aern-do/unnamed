use cranelift_entity::{entity_impl, EntityList};
use unnamed_common::{EntityCtx, Span, Spanned, StrIdx};

use crate::{AstCtx, ExprIdx, Ident};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct StmtIdx(u32);
entity_impl!(StmtIdx, "Stmt");

pub type Stmts = EntityCtx<StmtIdx, Stmt>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    pub stmts: EntityList<StmtIdx>,
    pub span: Span,
}

impl Spanned for Block {
    type Ctx = ();

    fn span(&self, _ctx: &Self::Ctx) -> Span {
        self.span
    }
}

#[derive(Debug, Clone)]
pub enum Stmt {
    If(IfStmt),
    While(WhileStmt),
    Var(VarStmt),
    Return(ReturnStmt),

    Expr(ExprIdx),
}

impl Spanned for Stmt {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        match self {
            Stmt::If(if_stmt) => if_stmt.span(ctx),
            Stmt::While(while_stmt) => while_stmt.span(ctx),
            Stmt::Var(var_stmt) => var_stmt.span(&ctx),
            Stmt::Return(return_stmt) => return_stmt.span(&()),
            Stmt::Expr(expr_idx) => ctx.exprs[*expr_idx].span(ctx),
        }
    }
}

#[derive(Debug, Clone)]
pub struct IfStmt {
    pub test: ExprIdx,
    pub consequent: Block,
    pub alternate: Option<Alternate>,
}

impl Spanned for IfStmt {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        ctx.exprs[self.test].span(ctx)
            + self.consequent.span(&())
            + self.alternate.as_ref().map(|alternate| alternate.span(ctx))
    }
}

#[derive(Debug, Clone)]
pub enum Alternate {
    If(StmtIdx),
    Block(Block),
}

impl Spanned for Alternate {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        match self {
            Alternate::If(stmt_idx) => {
                let stmt = &ctx.stmts[*stmt_idx];
                stmt.span(ctx)
            }
            Alternate::Block(block) => block.span(&()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct VarStmt {
    pub name: Ident,
    pub init: ExprIdx,
}

impl Spanned for VarStmt {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        self.name.span(&()) + ctx.exprs[self.init].span(ctx)
    }
}

#[derive(Debug, Clone)]
pub struct WhileStmt {
    pub test: ExprIdx,
    pub body: Block,
}

impl Spanned for WhileStmt {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        ctx.exprs[self.test].span(ctx) + self.body.span(&())
    }
}

#[derive(Debug, Clone)]
pub struct ReturnStmt {
    pub value: Option<ExprIdx>,
    pub span: Span,
}

impl Spanned for ReturnStmt {
    type Ctx = ();

    fn span(&self, _ctx: &Self::Ctx) -> Span {
        self.span
    }
}
