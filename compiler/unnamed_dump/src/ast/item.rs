use unnamed_ast::{Arg, AstCtx, Field, FnItem, Item, StructItem};
use unnamed_common::{EntityListIterExt, Spanned};

use crate::{Node, ast::Dump};

impl<'s> Dump for Item {
    fn dump(&self, ctx: &AstCtx) -> Node {
        match self {
            Item::Fn(fn_item) => fn_item.dump(ctx),
            Item::Struct(struct_item) => struct_item.dump(ctx),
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

impl<'s> Dump for StructItem {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node =
            Node::new_static("StructItem", self.span(ctx)).field("name", self.name.dump(ctx));

        if !self.fields.is_empty() {
            let mut fields = Node::empty();

            for field in self.fields.iter(&ctx.fields.list_pool) {
                let field = ctx.fields[field];
                fields = fields.children(field.dump(ctx));
            }

            node = node.field("fields", fields)
        }

        node
    }
}

impl<'s> Dump for Field {
    fn dump(&self, ctx: &AstCtx) -> Node {
        Node::new_static("Field", self.span(ctx))
            .field("name", self.name.dump(ctx))
            .field("ty", ctx.types[self.ty].dump(ctx))
    }
}