pub mod expr;
pub mod item;
pub mod ty;

use crate::Node;
use unnamed_ast::{AstCtx, Ident, Program};
use unnamed_common::{EntityListIterExt, Spanned, interner};

pub trait Dump {
    fn dump(&self, ctx: &AstCtx) -> Node;
}

impl Dump for Ident {
    fn dump(&self, _ctx: &AstCtx) -> Node {
        let ident = interner::DEFAULT.get(self.ident);
        Node::new(ident, self.span(&()))
    }
}

impl Dump for Program {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node = Node::new_static("Program", self.span(ctx));

        if !self.items.is_empty() {
            for item in self.items.iter(&ctx.items.pool) {
                let item = &ctx.items[item];
                node = node.children(item.dump(ctx))
            }
        }

        node
    }
}
