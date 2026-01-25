pub mod item;
pub mod expr;
pub mod stmt;

use unnamed_ast::{AstCtx, Ident, Type};
use unnamed_common::Spanned;

use crate::Node;

pub trait Dump {
    fn dump(&self, ctx: &AstCtx) -> Node;
}

impl<'s> Dump for Ident<'s> {
    fn dump(&self, _ctx: &AstCtx) -> Node {
        Node::new(self.ident, self.span())
    }
}

impl<'s> Dump for Type<'s> {
    fn dump(&self, ctx: &AstCtx) -> Node {
        match self {
            Type::Ident(ty) => ty.dump(ctx),
        }
    }
}