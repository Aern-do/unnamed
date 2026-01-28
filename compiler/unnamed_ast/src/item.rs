use crate::{AstCtx, BlockExpr, Ident, Ty, TyIdx};
use cranelift_entity::{entity_impl, EntityList};
use unnamed_common::{EntityCtx, Span, Spanned};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ArgIdx(u32);
entity_impl!(ArgIdx, "Arg");

pub type Args = EntityCtx<ArgIdx, Arg>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct FieldIdx(u32);
entity_impl!(FieldIdx, "Field");

pub type Fields = EntityCtx<FieldIdx, Field>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ItemIdx(u32);
entity_impl!(ItemIdx, "Item");

pub type Items = EntityCtx<ItemIdx, Item>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Fn(FnItem),
    Struct(StructItem),
}

impl Spanned for Item {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        match self {
            Item::Fn(fn_item) => fn_item.span(ctx),
            Item::Struct(struct_item) => struct_item.span(ctx),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructItem {
    pub name: Ident,
    pub fields: EntityList<FieldIdx>,
}

impl Spanned for StructItem {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        self.name.span(&()) + ctx.fields.span_of(self.fields, ctx)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub name: Ident,
    pub ty: TyIdx,
}

impl Spanned for Field {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        self.name.span(&()) + ctx.types[self.ty].span(ctx)
    }
}
