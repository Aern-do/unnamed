use unnamed_common::{Span, Spanned};

use crate::Ident;

#[derive(Debug, Clone)]
pub enum Type<'s> {
    Ident(Ident<'s>),
}

impl<'s> Spanned for Type<'s> {
    fn span(&self) -> Span {
        match self {
            Type::Ident(ident) => ident.span(),
        }
    }
}
