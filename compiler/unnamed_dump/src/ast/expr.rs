use unnamed_ast::{AstCtx, BinOp, Expr, expr::BinExpr};

use crate::{Node, ast::Dump};

impl<'s> Dump for Expr<'s> {
    fn dump(&self, ctx: &AstCtx) -> Node {
        match self {
            // TODO: should be replaced with new Ident struct
            Expr::Ident(ident, span) => Node::new(ident, *span),
            Expr::Int(int, span) => Node::new(int, *span),
            Expr::Str(str, span) => Node::new(str, *span),
            Expr::Bin(bin_expr) => bin_expr.dump(ctx),
            Expr::Asgmt(asgmt_expr) => todo!(),
            Expr::Call(call_expr) => todo!(),
        }
    }
}

impl Dump for BinExpr {
    fn dump(&self, ctx: &AstCtx) -> Node {
        let lhs = &ctx.exprs[self.lhs];
        let rhs = &ctx.exprs[self.rhs];

        let op = match self.op {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Eq => "==",
            BinOp::Neq => "!=",
            BinOp::Lt => "<",
            BinOp::LtEq => "<=",
            BinOp::Gt => ">",
            BinOp::GtEq => ">=",
            BinOp::And => "&&",
            BinOp::Or => "||",
            BinOp::BitOr => "|",
            BinOp::BitAnd => "&",
            BinOp::BitXor => "^",
            BinOp::BitShl => "<<",
            BinOp::BitShr => ">>",
        };

        Node::new_static("BinExpr", self.span)
            .field("lhs", lhs.dump(ctx))
            .field("op", Node::new_static(op, self.span))
            .field("rhs", rhs.dump(ctx))
    }
}
