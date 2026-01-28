use cranelift_entity::{entity_impl, EntityList};
use unnamed_common::{EntityCtx, Span, Spanned};

use crate::{AstCtx, Ident};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TyIdx(u32);
entity_impl!(TyIdx, "Ty");

pub type Types = EntityCtx<TyIdx, Ty>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Named(Ident),
    Generic {
        name: Ident,
        params: EntityList<TyIdx>,
    },
}

impl Spanned for Ty {
    type Ctx = AstCtx;

    fn span(&self, ctx: &Self::Ctx) -> Span {
        match self {
            Ty::Named(ident) => ident.span(&()),
            Ty::Generic { name, params } => name.span(&()) + ctx.types.span_of(*params, ctx),
        }
    }
}
