use unnamed_common::{Span, Spanned};

use crate::{Block, Ident, Type};

#[derive(Debug, Clone)]
pub enum Item<'s> {
    Fn(FnItem<'s>),
}

impl<'s> Spanned for Item<'s> {
    fn span(&self) -> Span {
        match self {
            Item::Fn(fn_item) => fn_item.span(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct FnItem<'s> {
    pub name: Ident<'s>,
    pub args: Vec<Arg<'s>>,
    pub ret_ty: Type<'s>,
    pub block: Block,
}

impl<'s> Spanned for FnItem<'s> {
    fn span(&self) -> Span {
        self.name.span() + self.ret_ty.span() + self.block.span()
    }
}

#[derive(Debug, Clone)]
pub struct Arg<'s> {
    pub name: Ident<'s>,
    pub ty: Type<'s>,
}

impl<'s> Spanned for Arg<'s> {
    fn span(&self) -> Span {
        self.name.span() + self.ty.span()
    }
}
