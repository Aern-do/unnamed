use crate::{Pass, UnknownName};
use tracing::instrument;
use unnamed_common::{AsReport, EntityListIterExt, Report, Symbol};
use unnamed_ir::{Field, Ir, IrDb, Ty, TyIdx};

pub struct ResolveNames;

impl Pass<Ir> for ResolveNames {
    #[instrument(name = "resolve_names", skip_all)]
    fn run(&mut self, ir: Ir, db: &mut IrDb) -> Result<Ir, Report> {
        for mut idx in ir.tys.indices(&db.tys.pool) {
            let ty = idx.get(&db.tys.pool);
            let new_ty = self.run(ty, db)?;

            *(idx.get_mut(&mut db.tys.pool)) = new_ty;
        }

        Ok(ir)
    }
}

impl Pass<TyIdx> for ResolveNames {
    #[instrument(name = "resolve_ty", skip_all)]
    fn run(&mut self, ty: TyIdx, db: &mut IrDb) -> Result<TyIdx, Report> {
        let fields = if let Ty::Struct(struct_ty) = &db.tys[ty] {
            struct_ty.fields
        } else {
            return Ok(ty);
        };

        for field in fields.indices(&db.fields.pool) {
            let field = field.get(&db.fields.pool);
            let Field(ty) = db.fields[field];

            if let Ty::Unresolved(unresolved) = db.tys[ty] {
                let resolved_ty = try_resolve(unresolved, db)?;
                db.fields[field] = Field(resolved_ty);
            }
        }

        Ok(ty)
    }
}

pub fn try_resolve(unresolved: Symbol, db: &mut IrDb) -> Result<TyIdx, Report> {
    match db.symbols.tys.get(&unresolved.value) {
        Some((&idx, ..)) => Ok(idx),
        None => {
            let error = UnknownName {
                name: unresolved.value,
                span: unresolved.span,
            };

            Err(error.as_report())
        }
    }
}
