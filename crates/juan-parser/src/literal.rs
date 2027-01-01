use juan_ast::Literal;

use crate::{
    ParseResult, Parser,
    error::ParserError,
    lexer::token::{LiteralKind, LiteralToken, TokenKind},
};

impl Parser<'_, '_> {
    fn parse_literal(&self, lit: LiteralToken) -> ParseResult<Literal> {
        let text = self.lexer.resolve(lit.symbol);

        match lit.kind {
            LiteralKind::Int => text
                .parse()
                .map(Literal::Int)
                .map_err(|_| self.error(ParserError::IntegerLiteralOverflow)),

            LiteralKind::Float | LiteralKind::Str => Err(self.error(ParserError::InvalidLiteral)),
        }
    }

    pub(super) fn parse_literal_token(&self) -> ParseResult<Option<Literal>> {
        match self.current_token.kind {
            TokenKind::Literal(lit) => self.parse_literal(lit).map(Some),

            TokenKind::Identifier(symbol) => {
                Ok(self.keywords.bool_value(symbol).map(Literal::Bool))
            }

            _ => Ok(None),
        }
    }
}
