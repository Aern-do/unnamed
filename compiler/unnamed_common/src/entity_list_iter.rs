use std::ops::Range;

use cranelift_entity::{packed_option::ReservedValue, EntityList, EntityRef, ListPool};

pub trait EntityListIterExt<K: EntityRef + ReservedValue> {
    fn iter<'p>(self, list_pool: &'p ListPool<K>) -> EntityListIter<'p, K>;
    fn indices(&self, list_pool: &ListPool<K>) -> Range<usize>;
}

impl<K: EntityRef + ReservedValue> EntityListIterExt<K> for EntityList<K> {
    fn iter<'p>(self, list_pool: &'p ListPool<K>) -> EntityListIter<'p, K> {
        EntityListIter::new(self, list_pool)
    }

    fn indices(&self, list_pool: &ListPool<K>) -> std::ops::Range<usize> {
        0..self.len(list_pool)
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
