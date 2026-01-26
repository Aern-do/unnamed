use std::ops::Index;

use cranelift_entity::{packed_option::ReservedValue, EntityList, EntityRef, ListPool, PrimaryMap};

use crate::{Span, Spanned};

#[derive(Debug, Clone)]
pub struct EntityCtx<K: EntityRef + ReservedValue, V> {
    pub map: PrimaryMap<K, V>,
    pub list_pool: ListPool<K>,
}

impl<K: EntityRef + ReservedValue, V> EntityCtx<K, V> {
    pub fn new() -> Self {
        Self {
            map: PrimaryMap::new(),
            list_pool: ListPool::new(),
        }
    }

    pub fn push(&mut self, value: V) -> K {
        self.map.push(value)
    }
}

impl<K: EntityRef + ReservedValue, V: Spanned> EntityCtx<K, V> {
    pub fn span_of(&self, list: EntityList<K>, ctx: &V::Ctx) -> Option<Span> {
        if list.is_empty() {
            return None;
        }

        let span = list.get(0, &self.list_pool)?;
        let mut span = self.map.get(span)?.span(ctx);

        for idx in 0..(list.len(&self.list_pool) - 1) {
            let idx = idx + 1;

            let entity_span = list.get(idx, &self.list_pool)?;
            let entity_span = self.map.get(entity_span)?.span(ctx);

            span += entity_span;
        }

        Some(span)
    }
}

impl<K: EntityRef + ReservedValue, V> Index<K> for EntityCtx<K, V> {
    type Output = V;

    fn index(&self, index: K) -> &Self::Output {
        &self.map[index]
    }
}
