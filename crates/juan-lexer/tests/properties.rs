use juan_lexer::{Lexer, tokens::TokenKind};
use proptest::prelude::*;

proptest! {
    #[test]
    fn unicode_input_advances_on_tokens_and_errors(src in any::<String>()) {
        let mut lexer = Lexer::new(&src);
        let mut end = 0;
        for _ in 0..=src.len() {
            let span = match lexer.next_token() {
                Ok(token) if token.kind == TokenKind::Eof => {
                    prop_assert_eq!(token.span.range(), src.len()..src.len());
                    prop_assert_eq!(lexer.next_token().unwrap(), token);
                    return Ok(());
                }
                Ok(token) => token.span,
                Err(error) => error.span,
            };
            let range = span.range();
            prop_assert!(range.start >= end);
            prop_assert!(!range.is_empty());
            prop_assert!(src.get(range.clone()).is_some());
            end = range.end;
        }
        prop_assert!(false, "lexer did not reach EOF within the byte budget");
    }

    #[test]
    fn keyword_prefixes_with_suffixes_stay_one_identifier(
        prefix in prop::sample::select(vec!["fn", "let", "if", "else", "true", "false", "module"]),
        suffix in "[a-zA-Z0-9_]{1,32}",
    ) {
        let src = format!("{prefix}{suffix}");
        let mut lexer = Lexer::new(&src);
        let token = lexer.next_token().unwrap();
        prop_assert_eq!(token.kind, TokenKind::Identifier);
        prop_assert_eq!(token.span.text(&src), src.as_str());
        prop_assert_eq!(lexer.next_token().unwrap().kind, TokenKind::Eof);
    }
}
