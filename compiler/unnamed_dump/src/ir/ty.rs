use std::fmt::{Display, Formatter, Result};

use crate::{
    Node,
    ir::{Dump, ir_node},
};
use unnamed_common::{EntityListIterExt, Symbol, interner};
use unnamed_ir::{FieldIdx, IrDb, Size, Ty, TyIdx};

fn dump_ty_compact(ty_idx: TyIdx, ctx: &IrDb) -> (Node, Ty, Symbol) {
    let symbol = ctx.symbols.tys[ty_idx];
    let ty = ctx.tys[ty_idx];
    let node = ir_node("Type", ty_idx, symbol).field("kind", Node::new_empty(TyKindDisplay(&ty)));

    (node, ty, symbol)
}

impl Dump for TyIdx {
    fn dump(&self, db: &IrDb) -> Node {
        let (mut node, ty, ..) = dump_ty_compact(*self, db);

        if let Ty::Struct(struct_ty) = ty {
            let mut fields = Node::empty();

            for field in struct_ty.fields.iter(&db.fields.pool) {
                fields = fields.children(field.dump(db));
            }

            node = node.field("fields", fields)
        }

        node
    }
}

impl Dump for FieldIdx {
    fn dump(&self, ctx: &IrDb) -> Node {
        let symbol = ctx.symbols.fields[*self];
        let field = ctx.fields[*self];

        let (ty, ..) = dump_ty_compact(field.0, ctx);
        ir_node("Field", *self, symbol).field("ty", ty)
    }
}

#[derive(Debug)]
pub struct TyKindDisplay<'t>(&'t Ty);

impl<'t> Display for TyKindDisplay<'t> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self.0 {
            Ty::Int(size) => write!(f, "int{}", display_size(*size)),
            Ty::Uint(size) => write!(f, "uint{}", display_size(*size)),
            Ty::Struct(_) => write!(f, "struct"),
            Ty::Unresolved(symbol) => {
                let symbol = interner::DEFAULT.get(symbol.value);

                write!(f, "unresolved:{symbol}")
            }
        }
    }
}

fn display_size(size: Size) -> &'static str {
    match size {
        Size::Size8 => "8",
        Size::Size16 => "16",
        Size::Size32 => "32",
        Size::Size64 => "64",
    }
}
