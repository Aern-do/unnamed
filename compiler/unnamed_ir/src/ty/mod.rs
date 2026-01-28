use cranelift_entity::EntityList;
use unnamed_common::{EntityCtx, Symbol, define_idxs};

define_idxs! {
    pub struct TyIdx;
    pub struct FieldIdx;

}

pub type Tys = EntityCtx<TyIdx, Ty>;
pub type Fields = EntityCtx<FieldIdx, Field>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Int(Size),
    Uint(Size),

    Struct(Struct),
    Unresolved(Symbol),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Size8,
    Size16,
    Size32,
    Size64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Struct {
    pub fields: EntityList<FieldIdx>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field(pub TyIdx);
