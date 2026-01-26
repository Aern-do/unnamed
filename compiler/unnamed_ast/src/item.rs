use crate::{AstCtx, BlockExpr, Ident, Ty};
use cranelift_entity::{entity_impl, EntityList};
use unnamed_common::{EntityCtx, Span, Spanned};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ArgIdx(u32);
entity_impl!(ArgIdx, "Arg");

pub type Args = EntityCtx<ArgIdx, Arg>;

#[derive(Debug, Clone)]
pub enum Item {
    Fn(FnItem),
}

impl Spanned for Item {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        match self {
            Item::Fn(fn_item) => fn_item.span(ctx),
        }
    }
}

#[derive(Debug, Clone)]
pub struct FnItem {
    pub name: Ident,
    pub args: EntityList<ArgIdx>,
    pub ret_ty: Ty,
    pub block: BlockExpr,
}

impl Spanned for FnItem {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        self.name.span(&())
            + ctx.args.span_of(self.args, ctx)
            + self.ret_ty.span(ctx)
            + self.block.span(&())
    }
}

#[derive(Debug, Clone)]
pub struct Arg {
    pub name: Ident,
    pub ty: Ty,
}

impl Spanned for Arg {
    type Ctx = AstCtx;

    fn span(&self, ctx: &AstCtx) -> Span {
        self.name.span(&()) + self.ty.span(ctx)
    }
}
