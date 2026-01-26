use unnamed_ast::{AstCtx, Ty};

use crate::{Node, ast::Dump};

impl<'s> Dump for Ty {
    fn dump(&self, ctx: &AstCtx) -> Node {
        match self {
            Ty::Named(ty) => ty.dump(ctx),
            _ => todo!(),
        }
    }
}
