use cranelift_entity::EntityList;
use unnamed_common::{EntityCtx, define_idxs};

use crate::Ty;

define_idxs! {
    pub struct FnIdx;
    pub struct LocalIdx;
}

pub type Fns = EntityCtx<FnIdx, Fn>;
pub type Locals = EntityCtx<LocalIdx, Local>;

#[derive(Debug, Clone, Copy)]
pub struct Fn {
    pub params: EntityList<LocalIdx>,
    pub ret_ty: Ty,
}

#[derive(Debug, Clone, Copy)]
pub struct Local {
    pub ty: Ty,
}
