use crate::error::DevError;
use juan_lexer::{Lexer, tokens::TokenKind};

pub fn run(input: &str) -> Result<(), DevError> {
    let mut lexer = Lexer::new(input);
    let width = (input.len().to_string().len() * 2 + 2).max(12);
    println!("{:<width$} {:<20} TEXT", "OFFSET", "KIND");
    loop {
        let token = lexer.next_token()?;
        let range = format!("{:?}", token.span.range());
        let kind = format!("{:?}", token.kind);
        println!("{range:<width$} {kind:<20} {:?}", token.span.text(input));
        if token.kind == TokenKind::Eof {
            return Ok(());
        }
    }
}
