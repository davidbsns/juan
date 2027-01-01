use juan_ast::TypeRef;

use crate::{ParseResult, Parser};

impl Parser<'_, '_> {
    pub(super) fn parse_type(&mut self) -> ParseResult<TypeRef> {
        let name = self.parse_ident()?;

        Ok(TypeRef { name })
    }
}
