pub mod error;
pub mod lower;
pub mod util;
pub use util::*;

use unnamed_ast::AstCtx;
use unnamed_common::{Report, Span, Symbol, interner};
use unnamed_ir::{IrDb, Size, Ty};

pub trait Lower {
    type Output;

    fn lower(self, ctx: &AstCtx, ictx: &mut IrDb) -> Result<Self::Output, Report>;
}

pub fn register_primitives(ictx: &mut IrDb) {
    let primitives = [
        ("int8", Ty::Int(Size::Size8)),
        ("int16", Ty::Int(Size::Size16)),
        ("int32", Ty::Int(Size::Size32)),
        ("int64", Ty::Int(Size::Size64)),
        ("uint8", Ty::Uint(Size::Size8)),
        ("uint16", Ty::Uint(Size::Size16)),
        ("uint32", Ty::Uint(Size::Size32)),
        ("uint64", Ty::Uint(Size::Size64)),
    ];

    for (name, ty) in primitives {
        let name = interner::DEFAULT.insert(name);
        let ty = ictx.tys.push(ty);

        ictx.symbols.tys.insert(ty, Symbol::new(name, Span::DUMMY));
    }
}
