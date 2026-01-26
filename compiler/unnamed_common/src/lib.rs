pub mod entity_ctx;
pub mod entity_list_iter;
pub mod index_vec;
pub mod interner;
pub mod source;
pub mod source_cache;
pub mod span;

pub use entity_ctx::*;
pub use entity_list_iter::*;
pub use index_vec::*;
pub use interner::{Interner, StrIdx};
pub use source::*;
pub use source_cache::*;
pub use span::*;

pub type Report<'s> = ariadne::Report<'s, SourceSpan<'s>>;
pub trait IntoReport {
    fn into_report<'s>(self, source: Source<'s>) -> Report<'s>;
}
