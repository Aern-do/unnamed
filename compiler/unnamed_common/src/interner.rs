use std::sync::LazyLock;

use boxcar::Vec;
use dashmap::{DashMap, Entry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrIdx(u32);

#[derive(Debug, Clone)]
pub struct Interner {
    strs: Vec<String>,
    map: DashMap<String, StrIdx>,
}

impl Interner {
    pub fn new() -> Self {
        Self {
            strs: Vec::new(),
            map: DashMap::new(),
        }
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

    pub fn get(&self, StrIdx(idx): StrIdx) -> &str {
        &self.strs[idx as usize]
    }
}

pub static DEFAULT: LazyLock<Interner> = LazyLock::new(Interner::new);
