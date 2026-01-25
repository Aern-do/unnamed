use unnamed_ast::{Arg, AstCtx, FnItem, Item};
use unnamed_common::Spanned;

use crate::{Node, ast::Dump};

impl<'s> Dump for Item<'s> {
    fn dump(&self, ctx: &AstCtx) -> Node {
        match self {
            Item::Fn(fn_item) => fn_item.dump(ctx),
        }
    }
}

impl<'s> Dump for FnItem<'s> {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node = Node::new_static("FnItem", self.span()).field("name", self.name.dump(ctx));

        if !self.args.is_empty() {
            let mut args = Node::empty();
            for arg in &self.args {
                args = args.children(arg.dump(ctx));
            }

            node = node.field("args", args);
        }

        node.field("ret_ty", self.ret_ty.dump(ctx)).field("body", self.block.dump(ctx))
    }
}

impl<'s> Dump for Arg<'s> {
    fn dump(&self, ctx: &AstCtx) -> Node {
        Node::new_static("Arg", self.span())
            .field("name", self.name.dump(ctx))
            .field("type", self.ty.dump(ctx))
    }
}
