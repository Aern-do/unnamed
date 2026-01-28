use unnamed_ast::{AstCtx, Ty};
use unnamed_common::Report;
use unnamed_ir::{self as ir, IrDb, TyIdx};

use crate::{Lower, symbol_from_ident};

impl Lower for Ty {
    type Output = TyIdx;

    fn lower(self, _ctx: &AstCtx, ictx: &mut IrDb) -> Result<Self::Output, Report> {
        match self {
            Ty::Named(ty) => {
                if let Some((ty, ..)) = ictx.symbols.tys.get(&ty.ident) {
                    Ok(*ty)
                } else {
                    let symbol = symbol_from_ident(ty);
                    let ty_idx = ictx.tys.push(ir::Ty::Unresolved(symbol));
                    Ok(ty_idx)
                }
            }
            Ty::Generic { .. } => unimplemented!(),
        }
    }
}
