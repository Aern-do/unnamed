use cranelift_entity::EntityList;
use unnamed_ast::{AstCtx, Item, Program};
use unnamed_common::{EntityListIterExt, Report};
use unnamed_ir::{Ir, IrDb, Ty};

use crate::{Lower, symbol_from_ident};

pub mod item;
pub mod ty;

impl Lower for Program {
    type Output = Ir;

    fn lower(self, ctx: &AstCtx, ir_db: &mut IrDb) -> Result<Self::Output, Report> {
        let mut tys = EntityList::new();

        for item in self.items.iter(&ctx.items.pool) {
            let item = ctx.items[item];

            match item {
                Item::Struct(struct_item) => {
                    let result = struct_item.lower(ctx, ir_db)?;

                    let struct_idx = ir_db.tys.push(Ty::Struct(result));
                    ir_db
                        .symbols
                        .tys
                        .insert(struct_idx, symbol_from_ident(struct_item.name));

                    tys.push(struct_idx, &mut ir_db.tys.pool);
                }
                _ => todo!(),
            }
        }

        Ok(Ir { tys })
    }
}
