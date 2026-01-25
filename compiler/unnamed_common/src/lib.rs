pub mod index_vec;
pub mod source;
pub mod source_cache;
pub mod span;

pub use index_vec::{Index, IndexVec};
pub use source::{Source, SourceSpan};
pub use source_cache::SourceCache;
pub use span::{Position, Span, Spanned};

pub type Report<'s> = ariadne::Report<'s, SourceSpan<'s>>;
pub trait IntoReport {
    fn into_report<'s>(self, source: Source<'s>) -> Report<'s>;
}