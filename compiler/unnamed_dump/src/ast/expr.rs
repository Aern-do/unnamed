use unnamed_ast::{Alternate, AstCtx, BinExpr, BlockExpr, Expr, IfExpr};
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
            Expr::Bin(bin_expr) => bin_expr.dump(ctx),
            Expr::Asgmt(_asgmt_expr) => todo!(),
            Expr::Call(_call_expr) => todo!(),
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
