pub mod expr;
pub mod item;
pub mod ty;

use cranelift_entity::EntityList;
pub use expr::*;
pub use item::*;
pub use ty::*;
use unnamed_common::{Interner, Span, Spanned, StrIdx};

#[derive(Debug, Default)]
pub struct AstCtx {
    pub exprs: Exprs,
    pub items: Items,
    pub types: Types,
    pub args: Args,
    pub fields: Fields,
    pub field_inits: FieldInits,
}

impl AstCtx {
    pub fn new() -> Self {
        Self {
            exprs: Exprs::new(),
            items: Items::new(),
            types: Types::new(),
            args: Args::new(),
            fields: Fields::new(),
            field_inits: FieldInits::new(),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Ident {
    pub ident: StrIdx,
    pub span: Span,
}

impl Ident {
    pub fn value<'i>(&self, interner: &'i Interner) -> &'i str {
        interner.get(self.ident)
    }
}

impl Spanned for Ident {
    type Ctx = ();

    fn span(&self, _ctx: &Self::Ctx) -> Span {
        self.span
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Program {
    pub items: EntityList<ItemIdx>,
}

impl Spanned for Program {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        ctx.items.span_of(self.items, ctx).unwrap_or(Span::DUMMY)
    }
}
