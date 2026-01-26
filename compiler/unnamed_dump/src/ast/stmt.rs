use unnamed_ast::{AstCtx, Block, Stmt};
use unnamed_common::{EntityListIterExt, Spanned};

use crate::{Node, ast::Dump};

impl<'s> Dump for Stmt {
    fn dump(&self, ctx: &AstCtx) -> Node {
        match self {
            Stmt::Expr(expr) => {
                let expr = &ctx.exprs[*expr];
                expr.dump(ctx)
            }
            _ => todo!(),
        }
    }
}

impl Dump for Block {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node = Node::new_static("Block", self.span(&()));

        for stmt in self.stmts.iter(&ctx.stmts.list_pool) {
            let stmt = &ctx.stmts[stmt];
            node = node.children(stmt.dump(ctx))
        }

        node
    }
}
