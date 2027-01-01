use juan_diagnostics::render::{Diagnostic, IntoDiagnostic};
use juan_lexer::Punctuation;
use juan_span::Span;
use thiserror::Error;

use crate::{
    lexer::error::LexerError,
    token::{TokenDescription, exp},
};

#[derive(Debug, Error)]
pub enum ParserError {
    #[error("unexpected token, found {0}")]
    UnexpectedToken(TokenDescription),

    #[error("expected {expected}, found {found}")]
    ExpectedToken {
        expected: TokenDescription,
        found: TokenDescription,
    },

    #[error("expected {}, found {found}", alternatives(.expected))]
    ExpectedOneOf {
        expected: Vec<TokenDescription>,
        found: TokenDescription,
    },

    #[error("integer literal is too large")]
    IntegerLiteralOverflow,

    #[error("invalid literal")]
    InvalidLiteral,

    #[error("expected expression, found {found}")]
    ExpectedExpression { found: TokenDescription },

    #[error("expected declaration, found {found}")]
    ExpectedDeclaration { found: TokenDescription },

    #[error("unclosed delimiter, expected `{expected}`")]
    UnclosedDelimiter {
        opening: Span,
        expected: Punctuation,
    },

    #[error("comparison operators cannot be chained")]
    ChainedComparison { previous: Span },

    #[error("missing variable initializer")]
    MissingInitializer,

    #[error("expected identifier, found {found}")]
    ExpectedIdentifier { found: TokenDescription },

    #[error(transparent)]
    Lexer(#[from] LexerError),
}

impl IntoDiagnostic for ParserError {
    fn into_diagnostic(self, span: Span) -> Diagnostic {
        let diagnostic = || Diagnostic::error(span, self.to_string());
        match self {
            Self::UnexpectedToken(found) => diagnostic().code("E0101").label(
                span,
                match found {
                    exp!(Eof) => "The file ends here",
                    exp!(Newline) => "Unexpected line break here",
                    _ => "This token cannot appear here",
                },
            ),
            Self::ExpectedToken { expected, .. } => diagnostic()
                .code("E0102")
                .label(span, &format!("Expected {expected} here")),
            Self::ExpectedOneOf { ref expected, .. } => diagnostic()
                .code("E0103")
                .label(span, &format!("Expected {} here", alternatives(expected))),
            Self::IntegerLiteralOverflow => diagnostic()
                .code("E0105")
                .label(
                    span,
                    "This literal exceeds the largest supported unsigned 128-bit value",
                )
                .help("Use a smaller integer literal."),
            Self::InvalidLiteral => diagnostic()
                .code("E0106")
                .label(span, "Expected an integer or boolean literal here"),
            Self::ExpectedExpression { .. } => diagnostic()
                .code("E0107")
                .label(span, "An expression is required here"),
            Self::ExpectedDeclaration { .. } => diagnostic()
                .code("E0108")
                .label(span, "Expected a function declaration here")
                .help("Place executable statements inside a function."),
            Self::UnclosedDelimiter { opening, expected } => diagnostic()
                .code("E0109")
                .label(opening, "Opened here")
                .label(span, &format!("Expected `{expected}` here")),
            Self::ChainedComparison { previous } => diagnostic()
                .code("E0110")
                .label(previous, "First comparison")
                .label(span, "Second comparison")
                .help("Split the comparisons into separate expressions."),
            Self::MissingInitializer => diagnostic()
                .code("E0111")
                .label(span, "Expected a value after `=`")
                .help("Initialize the variable with an expression, for example `let x: i32 = 0`."),
            Self::ExpectedIdentifier { .. } => diagnostic()
                .code("E0112")
                .label(span, "Expected an identifier here"),
            Self::Lexer(error) => error.into_diagnostic(span),
        }
    }
}

fn alternatives(tokens: &[TokenDescription]) -> String {
    match tokens {
        [] => "valid token".into(),
        [only] => only.to_string(),
        [first, second] => format!("{first} or {second}"),
        [rest @ .., last] => {
            let names = rest
                .iter()
                .map(|t| t.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            format!("{names}, or {last}")
        }
    }
}
