use crate::{AstCtx, Ident, TyIdx};
use cranelift_entity::{entity_impl, EntityList};
use unnamed_common::{entity_ctx::EntityCtx, Span, Spanned, StrIdx};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ExprIdx(u32);
entity_impl!(ExprIdx, "Expr");

pub type Exprs = EntityCtx<ExprIdx, Expr>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct FieldInitIdx(u32);
entity_impl!(FieldInitIdx, "FieldInit");

pub type FieldInits = EntityCtx<FieldInitIdx, FieldInit>;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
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
    BitShr,
}

impl BinOp {
    pub fn as_str(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Eq => "==",
            BinOp::Neq => "!=",
            BinOp::Lt => "<",
            BinOp::LtEq => "<=",
            BinOp::Gt => ">",
            BinOp::GtEq => ">=",
            BinOp::And => "&&",
            BinOp::Or => "||",
            BinOp::BitOr => "|",
            BinOp::BitAnd => "&",
            BinOp::BitXor => "^",
            BinOp::BitShl => "<<",
            BinOp::BitShr => ">>",
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Expr {
    Ident(Ident),
    Int(Span, u64),
    Str(Span, StrIdx),

    Block(BlockExpr),
    If(IfExpr),
    While(WhileExpr),
    Var(VarExpr),
    Return(ReturnExpr),

    Bin(BinExpr),
    StructInit(StructInitExpr),
    FieldAccess(FieldAccessExpr),
    Asgmt(AsgmtExpr),
    Call(CallExpr),
}

impl Spanned for Expr {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        match self {
            Expr::Ident(ident) => ident.span(&()),
            Expr::Int(span, ..) => *span,
            Expr::Str(span, ..) => *span,
            Expr::Block(block_expr) => block_expr.span(&()),
            Expr::If(if_expr) => if_expr.span(&ctx),
            Expr::While(while_expr) => while_expr.span(&ctx),
            Expr::Var(var_expr) => var_expr.span(ctx),
            Expr::Return(return_expr) => return_expr.span(&()),
            Expr::Bin(bin_expr) => bin_expr.span(&()),
            Expr::StructInit(struct_init_expr) => struct_init_expr.span(ctx),
            Expr::FieldAccess(field_access) => field_access.span(ctx),
            Expr::Asgmt(asgmt_expr) => asgmt_expr.span(&()),
            Expr::Call(call_expr) => call_expr.span(&()),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct BlockExpr {
    pub exprs: EntityList<ExprIdx>,
    pub tail: Option<ExprIdx>,

    pub span: Span,
}

impl Spanned for BlockExpr {
    type Ctx = ();

    fn span(&self, _ctx: &Self::Ctx) -> Span {
        self.span
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct BinExpr {
    pub lhs: ExprIdx,
    pub op: BinOp,
    pub rhs: ExprIdx,

    pub span: Span,
}

impl Spanned for BinExpr {
    type Ctx = ();

    fn span(&self, _ctx: &Self::Ctx) -> Span {
        self.span
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructInitExpr {
    pub name: Ident,
    pub fields: EntityList<FieldInitIdx>,
}

impl Spanned for StructInitExpr {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        self.name.span(&()) + ctx.field_inits.span_of(self.fields, ctx)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldInit {
    pub name: Ident,
    pub value: Option<ExprIdx>,
}

impl Spanned for FieldInit {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        self.name.span(&()) + self.value.map(|value| ctx.exprs[value].span(ctx))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldAccessExpr {
    pub target: ExprIdx,
    pub field: Ident,
}

impl Spanned for FieldAccessExpr {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        ctx.exprs[self.target].span(ctx) + self.field.span(&())
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct AsgmtExpr {
    pub var: Ident,
    pub value: ExprIdx,

    pub span: Span,
}

impl Spanned for AsgmtExpr {
    type Ctx = ();

    fn span(&self, _ctx: &Self::Ctx) -> Span {
        self.span
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct CallExpr {
    pub name: Ident,
    pub args: EntityList<ExprIdx>,

    pub span: Span,
}

impl Spanned for CallExpr {
    type Ctx = ();

    fn span(&self, _ctx: &Self::Ctx) -> Span {
        self.span
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct IfExpr {
    pub test: ExprIdx,
    pub consequent: BlockExpr,
    pub alternate: Option<Alternate>,
}

impl Spanned for IfExpr {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        ctx.exprs[self.test].span(ctx)
            + self.consequent.span(&())
            + self.alternate.map(|alternate| alternate.span(ctx))
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Alternate {
    If(ExprIdx),
    Block(BlockExpr),
}

impl Spanned for Alternate {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        match self {
            Alternate::If(expr_idx) => ctx.exprs[*expr_idx].span(ctx),
            Alternate::Block(block_expr) => block_expr.span(&()),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct WhileExpr {
    pub test: ExprIdx,
    pub body: BlockExpr,
}

impl Spanned for WhileExpr {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        ctx.exprs[self.test].span(ctx) + self.body.span(&())
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct VarExpr {
    pub name: Ident,
    pub ty: Option<TyIdx>,
    pub init: ExprIdx,
}

impl Spanned for VarExpr {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        self.name.span(&())
            + self.ty.map(|ty| ctx.types[ty].span(ctx))
            + ctx.exprs[self.init].span(ctx)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct ReturnExpr {
    pub value: Option<ExprIdx>,
    pub span: Span,
}

impl Spanned for ReturnExpr {
    type Ctx = ();

    fn span(&self, _ctx: &Self::Ctx) -> Span {
        self.span
    }
}
