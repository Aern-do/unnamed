use crate::{Lower, ensure_not_exists};
use cranelift_entity::EntityList;
use unnamed_ast::{AstCtx, Field, StructItem};
use unnamed_common::{EntityListIterExt, Report, Symbol};
use unnamed_ir::{self as ir, FieldIdx, IrDb, Struct};

impl Lower for StructItem {
    type Output = Struct;

    fn lower(self, ctx: &AstCtx, ictx: &mut IrDb) -> Result<Self::Output, Report> {
        ensure_not_exists(&ictx.symbols.tys, self.name.ident, self.name.span)?;

        let mut fields = EntityList::new();

        for field in self.fields.iter(&ctx.fields.pool) {
            let field_idx = ctx.fields[field].lower(ctx, ictx)?;
            fields.push(field_idx, &mut ictx.fields.pool);
        }

        Ok(Struct { fields })
    }
}

impl Lower for Field {
    type Output = FieldIdx;

    fn lower(self, ctx: &AstCtx, ictx: &mut IrDb) -> Result<Self::Output, Report> {
        let ty = ctx.types[self.ty].lower(ctx, ictx)?;

        let field_idx = ictx.fields.push(ir::Field(ty));
        ictx.symbols
            .fields
            .insert(field_idx, Symbol::new(self.name.ident, self.name.span));

        Ok(field_idx)
    }
}
