use std::{collections::HashMap, ops::Index};

use cranelift_entity::{EntityRef, SecondaryMap};

use crate::{Span, StrIdx};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Symbol {
    pub value: StrIdx,
    pub span: Span,
}

impl Default for Symbol {
    fn default() -> Self {
        Self {
            value: StrIdx::DUMMY,
            span: Span::DUMMY,
        }
    }
}

impl Symbol {
    pub fn new(value: StrIdx, span: Span) -> Self {
        Self { value, span }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolMap<K: EntityRef> {
    pub symbols: HashMap<StrIdx, K>,
    pub data: SecondaryMap<K, Symbol>,
}

impl<K: EntityRef> Default for SymbolMap<K> {
    fn default() -> Self {
        Self {
            symbols: HashMap::default(),
            data: SecondaryMap::default(),
        }
    }
}

impl<K: EntityRef> SymbolMap<K> {
    pub fn new() -> Self {
        Self {
            symbols: HashMap::new(),
            data: SecondaryMap::with_default(Symbol::default()),
        }
    }

    pub fn insert(&mut self, value: K, symbol: Symbol) {
        self.symbols.insert(symbol.value, value);
        self.data[value] = symbol;
    }

    pub fn get(&self, symbol: &StrIdx) -> Option<(&K, &Symbol)> {
        let key = self.symbols.get(symbol)?;
        let symbol = self.data.get(*key)?;

        Some((key, symbol))
    }

    pub fn get_by_key(&self, key: &K) -> &Symbol {
        &self.data[*key]
    }
}

impl<K: EntityRef> Index<K> for SymbolMap<K> {
    type Output = Symbol;

    fn index(&self, index: K) -> &Self::Output {
        &self.data[index]
    }
}
