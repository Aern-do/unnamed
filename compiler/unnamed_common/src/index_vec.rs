use std::{marker::PhantomData, ops};

pub trait Index {
    fn new(index: usize) -> Self;
    fn value(self) -> usize;
}

#[macro_export]
macro_rules! define_index_type {
    (
        $(#[$attr:meta])?
        $vis:vis struct $name:ident;
    ) => {
        $(#[$attr])?
        $vis struct $name(usize);

        impl $crate::Index for $name {
            fn new(index: usize) -> Self {
                $name(index)
            }

            fn value(self) -> usize {
                self.0
            }
        }
    };
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IndexVec<I, T> {
    inner: Vec<T>,
    _index: PhantomData<I>,
}

impl<I, T> Default for IndexVec<I, T> {
    fn default() -> Self {
        Self {
            inner: Vec::default(),
            _index: PhantomData,
        }
    }
}

impl<I: Index, T> IndexVec<I, T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn push(&mut self, value: T) -> I {
        let index = I::new(self.len());
        self.inner.push(value);

        index
    }
}

impl<I: Index, T> ops::Index<I> for IndexVec<I, T> {
    type Output = T;

    fn index(&self, index: I) -> &Self::Output {
        let index = index.value();
        &self.inner[index]
    }
}

#[cfg(test)]
mod tests {
    use crate::IndexVec;

    #[test]
    fn test_push() {
        define_index_type! {
            #[derive(Debug, PartialEq, Eq)]
            struct TestIdx;
        }

        let mut vec = IndexVec::<TestIdx, _>::new();
        let idx1 = vec.push(1);
        let idx2 = vec.push(2);

        assert_eq!(idx1, TestIdx(0));
        assert_eq!(idx2, TestIdx(1));
    }
}
