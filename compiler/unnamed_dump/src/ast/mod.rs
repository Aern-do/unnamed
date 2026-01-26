pub mod expr;
pub mod item;

use crate::Node;
use unnamed_ast::{AstCtx, Ident, Ty};
use unnamed_common::{Spanned, interner};

pub trait Dump {
    fn dump(&self, ctx: &AstCtx) -> Node;
}

impl<'s> Dump for Ident {
    fn dump(&self, _ctx: &AstCtx) -> Node {
        let ident = interner::DEFAULT.get(self.ident);
        Node::new(ident, self.span(&()))
    }
}

impl<'s> Dump for Ty {
    fn dump(&self, ctx: &AstCtx) -> Node {
        match self {
            Ty::Named(ty) => ty.dump(ctx),
            _ => todo!(),
        }
    }
}
