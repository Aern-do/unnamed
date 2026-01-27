use unnamed_ast::{
    Alternate, AsgmtExpr, AstCtx, BinExpr, BlockExpr, CallExpr, Expr, FieldAccessExpr, FieldInit,
    IfExpr, ReturnExpr, StructInitExpr, VarExpr, WhileExpr,
};
use unnamed_common::{EntityListIterExt, Spanned, interner};

use crate::{Node, ast::Dump};

impl<'s> Dump for Expr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        match self {
            Expr::Ident(ident) => ident.dump(ctx),
            Expr::Int(span, int) => Node::new(int, *span),
            Expr::Str(span, str) => {
                let str = interner::DEFAULT.get(*str);
                Node::new(str, *span)
            }
            Expr::Block(block_expr) => block_expr.dump(ctx),
            Expr::If(if_expr) => if_expr.dump(ctx),
            Expr::While(while_expr) => while_expr.dump(ctx),
            Expr::Var(var_expr) => var_expr.dump(ctx),
            Expr::Return(return_expr) => return_expr.dump(ctx),
            Expr::Bin(bin_expr) => bin_expr.dump(ctx),
            Expr::StructInit(struct_init_expr) => struct_init_expr.dump(ctx),
            Expr::FieldAccess(field_access_expr) => field_access_expr.dump(ctx),
            Expr::Asgmt(asgmt_expr) => asgmt_expr.dump(ctx),
            Expr::Call(call_expr) => call_expr.dump(ctx),
        }
    }
}

impl<'s> Dump for BlockExpr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node = Node::new_static("BlockExpr", self.span(&()));

        for expr in self.exprs.iter(&ctx.exprs.list_pool) {
            let expr = &ctx.exprs[expr];
            node = node.children(expr.dump(ctx))
        }

        if let Some(tail) = self.tail {
            let tail = &ctx.exprs[tail];
            node = node.field("tail", tail.dump(ctx))
        }

        node
    }
}

impl<'s> Dump for IfExpr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node = Node::new_static("IfExpr", self.span(ctx))
            .field("test", ctx.exprs[self.test].dump(ctx))
            .field("consequent", self.consequent.dump(ctx));

        if let Some(alternate) = self.alternate {
            node = node.field("alternate", alternate.dump(ctx))
        }

        node
    }
}

impl<'s> Dump for WhileExpr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        Node::new_static("WhileExpr", self.span(ctx))
            .field("test", ctx.exprs[self.test].dump(ctx))
            .field("body", self.body.dump(ctx))
    }
}

impl<'s> Dump for VarExpr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node =
            Node::new_static("VarExpr", self.span(ctx)).field("name", self.name.dump(ctx));

        if let Some(ty) = self.ty {
            let ty = &ctx.types[ty];

            node = node.field("ty", ty.dump(ctx));
        }

        node.field("init", ctx.exprs[self.init].dump(ctx))
    }
}

impl<'s> Dump for ReturnExpr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node = Node::new_static("ReturnExpr", self.span(&()));

        if let Some(value) = self.value {
            let value = ctx.exprs[value];
            node = node.children(value.dump(ctx))
        }

        node
    }
}

impl<'s> Dump for Alternate {
    fn dump(&self, ctx: &AstCtx) -> Node {
        match self {
            Alternate::If(expr_idx) => ctx.exprs[*expr_idx].dump(ctx),
            Alternate::Block(block_expr) => block_expr.dump(ctx),
        }
    }
}

impl Dump for BinExpr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let lhs = &ctx.exprs[self.lhs];
        let rhs = &ctx.exprs[self.rhs];

        Node::new_static("BinExpr", self.span)
            .field("lhs", lhs.dump(ctx))
            .field("op", Node::new_static(self.op.as_str(), self.span))
            .field("rhs", rhs.dump(ctx))
    }
}

impl Dump for StructInitExpr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node =
            Node::new_static("StructInitExpr", self.span(ctx)).field("name", self.name.dump(ctx));

        if !self.fields.is_empty() {
            let mut fields = Node::empty();

            for field in self.fields.iter(&ctx.field_inits.list_pool) {
                let field = ctx.field_inits[field];

                fields = fields.children(field.dump(ctx))
            }

            node = node.field("fields", fields)
        }

        node
    }
}

impl Dump for FieldInit {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node =
            Node::new_static("FieldInit", self.span(ctx)).field("name", self.name.dump(ctx));

        if let Some(value) = self.value {
            let value = &ctx.exprs[value];
            node = node.field("value", value.dump(ctx))
        }

        node
    }
}

impl Dump for FieldAccessExpr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        Node::new_static("FieldAccessExpr", self.span(ctx))
            .field("target", ctx.exprs[self.target].dump(ctx))
            .field("field", self.field.dump(ctx))
    }
}

impl Dump for AsgmtExpr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        Node::new_static("AsgmtExpr", self.span(&()))
            .field("var", self.var.dump(ctx))
            .field("value", ctx.exprs[self.value].dump(ctx))
    }
}

impl Dump for CallExpr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node =
            Node::new_static("CallExpr", self.span(&())).field("name", self.name.dump(ctx));

        if !self.args.is_empty() {
            let mut args = Node::empty();

            for arg in self.args.iter(&ctx.exprs.list_pool) {
                let arg = &ctx.exprs[arg];
                args = args.children(arg.dump(ctx));
            }

            node = node.field("args", args);
        }

        node
    }
}
