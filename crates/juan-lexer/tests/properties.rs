use juan_lexer::{Lexer, TokenKind};
use proptest::prelude::*;

proptest! {
    #[test]
    fn raw_tokens_cover_arbitrary_utf8_without_gaps(src in any::<String>()) {
        let mut lexer = Lexer::new(&src);
        let mut end = 0;
        for _ in 0..=src.len() {
            let token = lexer.next_token();
            if token.kind == TokenKind::Eof {
                prop_assert_eq!(end, src.len());
                prop_assert_eq!(token.len, 0);
                prop_assert_eq!(lexer.next_token(), token);
                return Ok(());
            }
            prop_assert!(token.len > 0);
            let next = end + token.len as usize;
            prop_assert!(src.get(end..next).is_some());
            end = next;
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
        let token = lexer.next_token();
        prop_assert_eq!(token.kind, TokenKind::Identifier);
        prop_assert_eq!(token.len as usize, src.len());
        prop_assert_eq!(lexer.next_token().kind, TokenKind::Eof);
    }
}
