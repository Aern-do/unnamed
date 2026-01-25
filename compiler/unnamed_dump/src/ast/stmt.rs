use unnamed_ast::{AstCtx, Block, Stmt};
use unnamed_common::Spanned;

use crate::{Node, ast::Dump};

impl<'s> Dump for Stmt<'s> {
    fn dump(&self, ctx: &AstCtx) -> Node {
        match self {
            Stmt::Expr(expr, _) => {
                let expr = &ctx.exprs[*expr];
                expr.dump(ctx)
            }
            _ => todo!()
        }
    }
}

impl Dump for Block {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let mut node = Node::new_static("Block", self.span());

        for stmt in &self.stmts {
            let stmt = &ctx.stmts[*stmt];
            node = node.children(stmt.dump(ctx))
        }

        node
    }
}