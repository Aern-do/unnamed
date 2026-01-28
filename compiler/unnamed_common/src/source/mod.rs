pub mod sources;
pub mod span;

pub use sources::*;
pub use span::*;

// TODO: temporary trait, should be removed once spans are calculated during parsing
pub trait Spanned {
    type Ctx;

    fn span(&self, ctx: &Self::Ctx) -> Span;
}

pub trait SpannedNoCtx {
    fn span(&self) -> Span;
}
