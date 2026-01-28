use cranelift_entity::SecondaryMap;

use crate::{Span, StrIdx};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metadata {
    pub span: Span,
    pub name: Option<StrIdx>,
}

impl Metadata {
    pub fn new(span: Span, name: StrIdx) -> Self {
        Self {
            span,
            name: Some(name),
        }
    }

    pub fn partial(span: Span) -> Self {
        Self { span, name: None }
    }
}

impl Default for Metadata {
    fn default() -> Self {
        Self {
            span: Span::DUMMY,
            name: None,
        }
    }
}

pub type MetadataMap<K> = SecondaryMap<K, Metadata>;
