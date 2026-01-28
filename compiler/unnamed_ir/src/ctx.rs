use unnamed_common::SymbolMap;

use crate::{FieldIdx, Fields, FnIdx, Fns, LocalIdx, Locals, TyIdx, Tys};

#[derive(Debug, Default, Clone)]
pub struct IrDb {
    pub tys: Tys,
    pub fns: Fns,
    pub locals: Locals,
    pub fields: Fields,

    pub symbols: Symbols,
}

impl IrDb {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Debug, Default, Clone)]
pub struct Symbols {
    pub tys: SymbolMap<TyIdx>,
    pub fns: SymbolMap<FnIdx>,
    pub locals: SymbolMap<LocalIdx>,
    pub fields: SymbolMap<FieldIdx>,
}

impl Symbols {
    pub fn new() -> Self {
        Self {
            tys: SymbolMap::new(),
            fns: SymbolMap::new(),
            locals: SymbolMap::new(),
            fields: SymbolMap::new(),
        }
    }
}
