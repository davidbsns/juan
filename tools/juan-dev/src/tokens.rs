use juan_lexer::{Lexer, TokenKind};

pub fn print(input: &str) {
    let mut lexer = Lexer::new(input);
    let mut offset = 0;
    let width = (input.len().to_string().len() * 2 + 2).max(12);
    println!("{:<width$} {:<28} TEXT", "OFFSET", "KIND");
    loop {
        let token = lexer.next_token();
        let start = offset;
        offset += token.len as usize;
        let range = format!("{start}..{offset}");
        let kind = format!("{:?}", token.kind);
        println!("{range:<width$} {kind:<28} {:?}", &input[start..offset]);
        if token.kind == TokenKind::Eof {
            break;
        }
    }
}
