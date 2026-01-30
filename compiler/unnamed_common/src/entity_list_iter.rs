use std::{marker::PhantomData, ops::Range};

use cranelift_entity::{packed_option::ReservedValue, EntityList, EntityRef, ListPool};

pub trait EntityListIterExt<K: EntityRef + ReservedValue> {
    fn iter<'p>(self, list_pool: &'p ListPool<K>) -> EntityListIter<'p, K>;
    fn indices(&self, list_pool: &ListPool<K>) -> EntityListIndicesIter<K>;
}

impl<K: EntityRef + ReservedValue> EntityListIterExt<K> for EntityList<K> {
    fn iter<'p>(self, list_pool: &'p ListPool<K>) -> EntityListIter<'p, K> {
        EntityListIter::new(self, list_pool)
    }

    fn indices(&self, list_pool: &ListPool<K>) -> EntityListIndicesIter<K> {
        EntityListIndicesIter {
            list: *self,
            current: 0,
            len: self.len(list_pool),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SafeIdx<K: EntityRef + ReservedValue> {
    idx: usize,
    list: EntityList<K>,
}

impl<K: EntityRef + ReservedValue> SafeIdx<K> {
    fn new(idx: usize, list: EntityList<K>) -> Self {
        Self { idx, list }
    }

    pub fn get(self, pool: &ListPool<K>) -> K {
        self.list.get(self.idx, pool).expect("invalid safe index")
    }

    pub fn get_mut<'p>(&'p mut self, pool: &'p mut ListPool<K>) -> &'p mut K {
        self.list
            .get_mut(self.idx, pool)
            .expect("invalid safe index")
    }
}

#[derive(Debug, Clone)]
pub struct EntityListIndicesIter<K: EntityRef + ReservedValue> {
    list: EntityList<K>,

    current: usize,
    len: usize,
}

impl<K: EntityRef + ReservedValue> Iterator for EntityListIndicesIter<K> {
    type Item = SafeIdx<K>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current > self.len {
            return None;
        }

        let safe_idx = SafeIdx::new(self.current, self.list);
        self.current += 1;

        Some(safe_idx)
    }
}

#[derive(Debug, Clone)]
pub struct EntityListIter<'p, K: EntityRef + ReservedValue> {
    entity_list: EntityList<K>,
    list_pool: &'p ListPool<K>,

    current: usize,
}

impl<'p, K: EntityRef + ReservedValue> EntityListIter<'p, K> {
    pub fn new(entity_list: EntityList<K>, list_pool: &'p ListPool<K>) -> Self {
        Self {
            entity_list,
            list_pool,
            current: 0,
        }
    }
}

impl<'p, K: EntityRef + ReservedValue> Iterator for EntityListIter<'p, K> {
    type Item = K;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current > self.entity_list.len(self.list_pool) {
            return None;
        };

        let entity = self.entity_list.get(self.current, self.list_pool)?;
        self.current += 1;
        Some(entity)
    }
}
