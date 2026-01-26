use tracing::instrument;
use unnamed_ast::{AstCtx, Ident, Ty};
use unnamed_lexer::Token;

use crate::{Error, Parse, Parser};

impl<'s> Parse<'s> for Ty<'s> {
    #[instrument(name = "parse_ty", skip_all)]
    fn parse<T>(parser: &mut Parser<'s, T>, ctx: &mut AstCtx<'s>) -> Result<Self, Error>
    where
        T: Iterator<Item = Token<'s>>,
    {
        let ident = Ident::parse(parser, ctx)?;

        Ok(Ty::Ident(ident))
    }
}
