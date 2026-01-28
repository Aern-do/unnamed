pub mod ctx;
pub mod program;
pub mod ty;

use cranelift_entity::EntityList;
pub use ctx::*;
pub use program::*;
pub use ty::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ir {
    pub tys: EntityList<TyIdx>,
}
