pub mod expr;
pub mod item;
pub mod stmt;
pub mod ty;
pub mod visitor;

use unnamed_common::{Span, Spanned};
pub use expr::{BinOp, Expr, ExprIdx, Exprs};
pub use item::*;
pub use stmt::{Alternate, AlternateKind, Block, IfStmt, Stmt, StmtIdx, Stmts, VarStmt};
pub use ty::*;
pub use visitor::Visitor;

#[derive(Debug, Default)]
pub struct AstCtx<'s> {
    pub exprs: Exprs<'s>,
    pub stmts: Stmts<'s>,
}

impl<'s> AstCtx<'s> {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone)]
pub struct Ident<'s> {
    pub ident: &'s str,
    pub span: Span,
}

impl<'s> Spanned for Ident<'s> {
    fn span(&self) -> Span {
        self.span
    }
}
