pub mod expr;
pub mod item;
pub mod ty;

pub use expr::*;
pub use item::*;
pub use ty::*;
use unnamed_common::{Span, Spanned, StrIdx};

#[derive(Debug)]
pub struct AstCtx {
    pub exprs: Exprs,
    pub types: Types,
    pub args: Args,
}

impl AstCtx {
    pub fn new() -> Self {
        Self {
            exprs: Exprs::new(),
            types: Types::new(),
            args: Args::new(),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Ident {
    pub ident: StrIdx,
    pub span: Span,
}

impl Spanned for Ident {
    type Ctx = ();

    fn span(&self, _ctx: &Self::Ctx) -> Span {
        self.span
    }
}
