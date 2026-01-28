use std::fmt::{Debug, Display};

use ariadne::{Cache, Source as AriadneSource};
use cranelift_entity::{PrimaryMap, SecondaryMap};

use crate::define_idxs;

define_idxs! {
    pub struct SourceIdx;
}

impl SourceIdx {
    pub const DUMMY: SourceIdx = SourceIdx(u32::MAX);
}

#[derive(Debug, Default)]
pub struct Sources<'s> {
    soucres: PrimaryMap<SourceIdx, AriadneSource<&'s str>>,
    file_names: SecondaryMap<SourceIdx, &'s str>,
}

impl<'s> Sources<'s> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, source: &'s str, file_name: &'s str) -> SourceIdx {
        let source = AriadneSource::from(source);
        let source = self.soucres.push(source);
        self.file_names[source] = file_name;

        source
    }

    pub fn get(&self, source: SourceIdx) -> &AriadneSource<&'s str> {
        &self.soucres[source]
    }

    pub fn get_file_name(&self, source: SourceIdx) -> &'s str {
        self.file_names[source]
    }
}

impl<'s> Cache<SourceIdx> for &Sources<'s> {
    type Storage = &'s str;

    fn fetch(&mut self, id: &SourceIdx) -> Result<&AriadneSource<Self::Storage>, impl Debug> {
        let source = self.get(*id);

        Ok::<_, ()>(source)
    }

    fn display<'a>(&self, id: &'a SourceIdx) -> Option<impl Display + 'a> {
        Some(self.get_file_name(*id).to_string())
    }
}
