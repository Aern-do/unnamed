use unnamed_ast::{Arg, AstCtx, FnItem, Item};
use unnamed_common::{EntityListIterExt, Spanned};

use crate::{Node, ast::Dump};

impl<'s> Dump for Item {
    fn dump(&self, ctx: &AstCtx) -> Node {
        match self {
            Item::Fn(fn_item) => fn_item.dump(ctx),
        }
    }
}

impl<'s> Dump for FnItem {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node =
            Node::new_static("FnItem", self.span(&ctx)).field("name", self.name.dump(ctx));

        if !self.args.is_empty() {
            let mut args = Node::empty();

            for arg in self.args.iter(&ctx.args.list_pool) {
                let arg = &ctx.args[arg];
                args = args.children(arg.dump(ctx));
            }

            node = node.field("args", args);
        }

        node.field("ret_ty", self.ret_ty.dump(ctx))
            .field("body", self.block.dump(ctx))
    }
}

impl<'s> Dump for Arg {
    fn dump(&self, ctx: &AstCtx) -> Node {
        Node::new_static("Arg", self.span(&ctx))
            .field("name", self.name.dump(ctx))
            .field("type", self.ty.dump(ctx))
    }
}
