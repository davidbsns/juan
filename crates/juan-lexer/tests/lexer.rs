use juan_lexer::{
    Lexer,
    error::LexerError,
    tokens::TokenKind::{self, *},
};

// Bound the number of reads even if a broken lexer stops advancing.
#[track_caller]
fn check(src: &str, expected: &[(TokenKind, &str)]) {
    let mut lexer = Lexer::new(src);
    let mut offset = 0;
    for &(kind, text) in expected {
        let rest = src[offset..].trim_start_matches([' ', '\t']);
        offset = src.len() - rest.len();
        let token = lexer
            .next_token()
            .unwrap_or_else(|err| panic!("{src:?} at byte {offset}: {err}"));
        assert_eq!(token.kind, kind, "{src:?} at byte {offset}");
        assert_eq!(
            token.span.unpack::<usize>(),
            (offset, text.len()),
            "{src:?}: {text:?}"
        );
        assert_eq!(token.span.text(src), text, "{src:?} at byte {offset}");
        offset += text.len();
    }
    assert!(
        src[offset..].trim_matches([' ', '\t']).is_empty(),
        "{src:?}"
    );
    let eof = lexer.next_token().expect("expected EOF");
    assert_eq!(eof.kind, Eof, "{src:?}");
    assert_eq!(eof.span.unpack::<usize>(), (src.len(), 0), "{src:?}");
    assert_eq!(lexer.next_token().unwrap(), eof, "unstable EOF for {src:?}");
}

#[test]
fn empty_and_horizontal_whitespace_only_inputs_end_at_source_length() {
    for src in ["", " ", "\t", "   \t \t"] {
        check(src, &[]);
    }
}

#[test]
fn all_keywords_require_an_exact_match() {
    for (kind, word) in [
        (Module, "module"),
        (Import, "import"),
        (Fn, "fn"),
        (Let, "let"),
        (Mut, "mut"),
        (If, "if"),
        (Else, "else"),
        (True, "true"),
        (False, "false"),
    ] {
        check(word, &[(kind, word)]);
        for ident in [
            format!("{word}2"),
            format!("_{word}"),
            format!("{word}_x"),
            word.to_uppercase(),
        ] {
            check(&ident, &[(Identifier, &ident)]);
        }
    }
}

#[test]
fn identifiers_include_underscores_digits_and_type_names() {
    for name in ["x", "_", "_a2", "Player_42", "i32", "bool", "a__b"] {
        check(name, &[(Identifier, name)]);
    }
}

#[test]
fn newline_spans_preserve_line_endings() {
    for nl in ["\n", "\r", "\r\n"] {
        let src = format!("  x\t{nl} {nl}\ty  ");
        check(
            &src,
            &[
                (Identifier, "x"),
                (Newline, nl),
                (Newline, nl),
                (Identifier, "y"),
            ],
        );
        check(nl, &[(Newline, nl)]);
    }
}

#[test]
fn punctuation_and_arithmetic_need_no_separators() {
    check(
        ".,():{}+-*/%",
        &[
            (Dot, "."),
            (Comma, ","),
            (LParen, "("),
            (RParen, ")"),
            (Colon, ":"),
            (LBrace, "{"),
            (RBrace, "}"),
            (Plus, "+"),
            (Minus, "-"),
            (Star, "*"),
            (Slash, "/"),
            (Percent, "%"),
        ],
    );
}

#[test]
fn operator_lookahead_handles_eof_and_adjacent_operands() {
    for (op, kind) in [
        ("=", Eq),
        ("!", Bang),
        ("<", Less),
        (">", Greater),
        ("==", EqEq),
        ("!=", BangEq),
        ("<=", LessEqual),
        (">=", GreaterEqual),
        ("=>", FatArrow),
    ] {
        check(op, &[(kind, op)]);
        check(
            &format!("x{op}y"),
            &[(Identifier, "x"), (kind, op), (Identifier, "y")],
        );
    }
}

#[test]
fn longest_operator_wins_without_consuming_the_next_one() {
    check(
        "===>!!=<>=",
        &[
            (EqEq, "=="),
            (FatArrow, "=>"),
            (Bang, "!"),
            (BangEq, "!="),
            (Less, "<"),
            (GreaterEqual, ">="),
        ],
    );
    check(
        "! = < = = >",
        &[
            (Bang, "!"),
            (Eq, "="),
            (Less, "<"),
            (Eq, "="),
            (Eq, "="),
            (Greater, ">"),
        ],
    );
}

#[test]
fn numbers_preserve_source_spelling_without_parsing_the_value() {
    for n in ["0", "0012", "2147483648", "999999999999999999999999999"] {
        check(n, &[(Int, n)]);
    }
    for n in ["0.0", "01.200", "123456.789"] {
        check(n, &[(Float, n)]);
    }
    check(
        "-42+3.5",
        &[(Minus, "-"), (Int, "42"), (Plus, "+"), (Float, "3.5")],
    );
}

#[test]
fn decimal_point_requires_digits_on_both_sides() {
    check("42.", &[(Int, "42"), (Dot, ".")]);
    check(".5", &[(Dot, "."), (Int, "5")]);
    check("1.2.3", &[(Float, "1.2"), (Dot, "."), (Int, "3")]);
    check("1.value", &[(Int, "1"), (Dot, "."), (Identifier, "value")]);
}

#[test]
fn quoted_text_includes_delimiters_and_preserves_utf8_byte_offsets() {
    check(
        "\"\"\"if != 1\" \"café 🦀\"+x",
        &[
            (Str, "\"\""),
            (Str, "\"if != 1\""),
            (Str, "\"café 🦀\""),
            (Plus, "+"),
            (Identifier, "x"),
        ],
    );
}

#[test]
fn unterminated_string_reports_one_error_then_eof() {
    for src in ["\"", "\"unfinished", "\"8 + true", "\"é"] {
        let mut lexer = Lexer::new(src);
        let error = lexer.next_token().unwrap_err();
        assert!(
            matches!(error.kind, LexerError::UnterminatedString),
            "{src:?}: {error:?}"
        );
        assert_eq!(error.span.unpack::<usize>(), (0, 1), "{src:?}");
        assert_eq!(error.span.text(src), "\"");
        let eof = lexer.next_token().unwrap();
        assert_eq!(eof.kind, Eof, "{src:?}");
        assert_eq!(eof.span.unpack::<usize>(), (src.len(), 0), "{src:?}");
    }
}

#[test]
fn complete_function_preserves_spans_across_lines() {
    check(
        "module game.math\r\nfn positive(x: i32): bool => x>=0\n",
        &[
            (Module, "module"),
            (Identifier, "game"),
            (Dot, "."),
            (Identifier, "math"),
            (Newline, "\r\n"),
            (Fn, "fn"),
            (Identifier, "positive"),
            (LParen, "("),
            (Identifier, "x"),
            (Colon, ":"),
            (Identifier, "i32"),
            (RParen, ")"),
            (Colon, ":"),
            (Identifier, "bool"),
            (FatArrow, "=>"),
            (Identifier, "x"),
            (GreaterEqual, ">="),
            (Int, "0"),
            (Newline, "\n"),
        ],
    );
}

#[test]
fn unsupported_characters_do_not_stall_the_lexer() {
    for invalid in ["@", "$", "é", "€", "🦀"] {
        let src = format!("{invalid}x");
        let mut lexer = Lexer::new(&src);
        let error = lexer.next_token().unwrap_err();
        assert!(
            matches!(error.kind, LexerError::InvalidCharacter),
            "{src:?}: {error:?}"
        );
        assert_eq!(error.span.unpack::<usize>(), (0, invalid.len()), "{src:?}");
        assert_eq!(error.span.text(&src), invalid);
        let next = lexer.next_token().unwrap();
        assert_eq!(next.kind, Identifier, "{src:?}");
        assert_eq!(next.span.unpack::<usize>(), (invalid.len(), 1), "{src:?}");
        assert_eq!(lexer.next_token().unwrap().kind, Eof, "{src:?}");
    }
}

#[test]
fn successive_errors_keep_byte_offsets_after_multibyte_characters() {
    let src = "x 🦀\r\n  \"unfinished";
    let mut lexer = Lexer::new(src);
    assert_eq!(lexer.next_token().unwrap().kind, Identifier);
    let invalid = lexer.next_token().unwrap_err();
    assert!(matches!(invalid.kind, LexerError::InvalidCharacter));
    assert_eq!(invalid.span.unpack::<usize>(), (2, 4));
    assert_eq!(lexer.next_token().unwrap().kind, Newline);
    let string = lexer.next_token().unwrap_err();
    assert!(matches!(string.kind, LexerError::UnterminatedString));
    assert_eq!(string.span.unpack::<usize>(), (10, 1));
    assert_eq!(string.span.text(src), "\"");
    assert_eq!(lexer.next_token().unwrap().kind, Eof);
}
