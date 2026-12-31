use juan_ast::TypeRef;
use juan_lexer::tokens::TokenKind;

use crate::{ParseResult, Parser};

impl Parser<'_> {
    pub(super) fn parse_type(&mut self) -> ParseResult<TypeRef> {
        let name = self.expect(TokenKind::Identifier)?.span;

        Ok(TypeRef { name })
    }
}
