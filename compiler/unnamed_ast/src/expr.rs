use smallvec::SmallVec;
use unnamed_common::{define_index_type, IndexVec, Span, Spanned};

define_index_type! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ExprIdx;
}

pub type Exprs<'s> = IndexVec<ExprIdx, Expr<'s>>;

#[derive(Debug, Clone)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,

    Eq,
    Neq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    And,
    Or,

    BitOr,
    BitAnd,
    BitXor,
    BitShl,
    BitShr
}

#[derive(Debug, Clone)]
pub enum Expr<'s> {
    Ident(&'s str, Span),
    Int(u64, Span),
    Str(String, Span),

    Bin(BinExpr),
    Asgmt(AsgmtExpr<'s>),
    Call(CallExpr<'s>)
}

#[derive(Debug, Clone)]
pub struct BinExpr {
    pub lhs: ExprIdx,
    pub op: BinOp,
    pub rhs: ExprIdx,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct AsgmtExpr<'s> {
    pub var: &'s str,
    pub value: ExprIdx,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct CallExpr<'s> {
    pub name: &'s str,
    pub args: SmallVec<ExprIdx, 16>,
    pub span: Span
}

impl<'s> Spanned for Expr<'s> {
    fn span(&self) -> Span {
        match self {
            Expr::Ident(.., span) => *span,
            Expr::Int(.., span) => *span,
            Expr::Str(.., span) => *span,
            Expr::Bin(bin) => bin.span,
            Expr::Asgmt(asgmt) => asgmt.span,
            Expr::Call(call) => call.span,
        }
    }
}
