use std::sync::LazyLock;

use boxcar::Vec;
use dashmap::{DashMap, Entry};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StrIdx(u32);

impl StrIdx {
    pub const DUMMY: StrIdx = StrIdx(u32::MAX);

    fn value(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Default, Clone)]
pub struct Interner {
    strs: Vec<String>,
    map: DashMap<String, StrIdx>,
}

impl Interner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert<S: ToString>(&self, str: S) -> StrIdx {
        let str = str.to_string();

        match self.map.entry(str.clone()) {
            Entry::Occupied(occupied) => *occupied.get(),
            Entry::Vacant(vacant) => {
                let idx = StrIdx(self.strs.push(str) as u32);
                vacant.insert(idx);

                idx
            }
        }
    }

    pub fn get(&self, idx: StrIdx) -> &str {
        if idx == StrIdx::DUMMY {
            return "-";
        }

        &self.strs[idx.value() as usize]
    }
}

pub static DEFAULT: LazyLock<Interner> = LazyLock::new(Interner::new);
