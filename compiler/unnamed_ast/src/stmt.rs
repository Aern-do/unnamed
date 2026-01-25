use smallvec::SmallVec;
use unnamed_common::{define_index_type, IndexVec, Span, Spanned};

use crate::ExprIdx;

define_index_type! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct StmtIdx;
}

pub type Stmts<'s> = IndexVec<StmtIdx, Stmt<'s>>;

#[derive(Debug, Clone)]
pub struct Block {
    pub stmts: SmallVec<StmtIdx, 32>,
    pub span: Span,
}

impl Spanned for Block {
    fn span(&self) -> Span {
        self.span
    }
}

#[derive(Debug, Clone)]
pub enum Stmt<'s> {
    If(IfStmt),
    While(WhileStmt),
    Var(VarStmt<'s>),
    Return(ReturnStmt),
    Expr(ExprIdx, Span),
}

#[derive(Debug, Clone)]
pub struct IfStmt {
    pub test: ExprIdx,
    pub consequent: Block,
    pub alternate: Option<Alternate>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Alternate {
    pub kind: AlternateKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum AlternateKind {
    If(StmtIdx),
    Block(Block),
}

#[derive(Debug, Clone)]
pub struct VarStmt<'s> {
    pub name: &'s str,
    pub init: ExprIdx,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct WhileStmt {
    pub test: ExprIdx,
    pub body: Block,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ReturnStmt {
    pub value: Option<ExprIdx>,
    pub span: Span,
}

impl<'s> Spanned for Stmt<'s> {
    fn span(&self) -> Span {
        match self {
            Stmt::If(if_stmt) => if_stmt.span,
            Stmt::While(while_stmt) => while_stmt.span,
            Stmt::Var(var_stmt) => var_stmt.span,
            Stmt::Return(return_stmt) => return_stmt.span,
            Stmt::Expr(.., span) => *span,
        }
    }
}
