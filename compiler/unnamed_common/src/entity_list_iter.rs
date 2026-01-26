use cranelift_entity::{packed_option::ReservedValue, EntityList, EntityRef, ListPool};

pub trait EntityListIterExt<K: EntityRef + ReservedValue> {
    fn iter<'p>(&self, list_pool: &'p ListPool<K>) -> EntityListIter<'_, 'p, K>;
}

impl<K: EntityRef + ReservedValue> EntityListIterExt<K> for EntityList<K> {
    fn iter<'p>(&self, list_pool: &'p ListPool<K>) -> EntityListIter<'_, 'p, K> {
        EntityListIter::new(self, list_pool)
    }
}

#[derive(Debug, Clone)]
pub struct EntityListIter<'e, 'p, K: EntityRef + ReservedValue> {
    entity_list: &'e EntityList<K>,
    list_pool: &'p ListPool<K>,

    current: usize,
}

impl<'e, 'p, K: EntityRef + ReservedValue> EntityListIter<'e, 'p, K> {
    pub fn new(entity_list: &'e EntityList<K>, list_pool: &'p ListPool<K>) -> Self {
        Self {
            entity_list,
            list_pool,
            current: 0,
        }
    }
}

impl<'e, 'p, K: EntityRef + ReservedValue> Iterator for EntityListIter<'e, 'p, K> {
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
