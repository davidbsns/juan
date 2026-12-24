use thiserror::Error;

#[derive(Debug, Error)]
pub enum LexerError {
    #[error("Invalid character")]
    InvalidCharacter,

    #[error("Unterminated String")]
    UnterminatedString,

    #[error("Invalid Escape Sequence")]
    InvalidEscapeSequence,
}
