use crate::{Error, Parse, Parser};
use tracing::instrument;
use unnamed_ast::{AstCtx, Ident, Ty};

impl<'s> Parse<'s> for Ty {
    #[instrument(name = "parse_ty", skip_all)]
    fn parse(parser: &mut Parser<'s>, ctx: &mut AstCtx) -> Result<Self, Error> {
        let name = Ident::parse(parser, ctx)?;

        Ok(Ty::Named(name))
    }
}
