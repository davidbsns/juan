use juan_lexer::{
    Lexer,
    Punctuation::*,
    TokenKind::{self, *},
};

const STRING: TokenKind = Str { terminated: true };
const UNTERMINATED: TokenKind = Str { terminated: false };

// Check every byte, including whitespace, without reading indefinitely on a stalled lexer.
#[track_caller]
fn check(src: &str, expected: &[(TokenKind, &str)]) {
    let mut lexer = Lexer::new(src);
    let mut offset = 0;
    for &(kind, text) in expected {
        let token = lexer.next_token();
        assert_eq!(token.kind, kind, "{src:?} at byte {offset}");
        assert_eq!(token.len as usize, text.len(), "{src:?} at byte {offset}");
        let end = offset + token.len as usize;
        assert_eq!(&src[offset..end], text, "{src:?} at byte {offset}");
        if let Punctuation(punct) = kind {
            assert_eq!(punct.to_string(), text);
        }
        offset = end;
    }
    assert_eq!(offset, src.len(), "{src:?}");
    let eof = lexer.next_token();
    assert_eq!(eof.kind, Eof, "{src:?}");
    assert_eq!(eof.len, 0, "{src:?}");
    assert_eq!(lexer.next_token(), eof, "unstable EOF for {src:?}");
}

#[test]
fn empty_input_and_whitespace_runs() {
    check("", &[]);
    for src in [" ", "\t", "   \t \t", "\u{c} \t"] {
        check(src, &[(Whitespace, src)]);
    }
}

#[test]
fn keywords_and_their_variants_are_raw_identifiers() {
    for word in [
        "module", "import", "fn", "let", "mut", "if", "else", "true", "false",
    ] {
        check(word, &[(Identifier, word)]);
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
fn newline_tokens_preserve_line_endings() {
    for nl in ["\n", "\r", "\r\n"] {
        let src = format!("  x\t{nl} {nl}\ty  ");
        check(
            &src,
            &[
                (Whitespace, "  "),
                (Identifier, "x"),
                (Whitespace, "\t"),
                (Newline, nl),
                (Whitespace, " "),
                (Newline, nl),
                (Whitespace, "\t"),
                (Identifier, "y"),
                (Whitespace, "  "),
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
            (Punctuation(Dot), "."),
            (Punctuation(Comma), ","),
            (Punctuation(LParen), "("),
            (Punctuation(RParen), ")"),
            (Punctuation(Colon), ":"),
            (Punctuation(LBrace), "{"),
            (Punctuation(RBrace), "}"),
            (Punctuation(Plus), "+"),
            (Punctuation(Minus), "-"),
            (Punctuation(Star), "*"),
            (Punctuation(Slash), "/"),
            (Punctuation(Percent), "%"),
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
        check(op, &[(Punctuation(kind), op)]);
        check(
            &format!("x{op}y"),
            &[
                (Identifier, "x"),
                (Punctuation(kind), op),
                (Identifier, "y"),
            ],
        );
    }
}

#[test]
fn longest_operator_wins_without_consuming_the_next_one() {
    check(
        "===>!!=<>=",
        &[
            (Punctuation(EqEq), "=="),
            (Punctuation(FatArrow), "=>"),
            (Punctuation(Bang), "!"),
            (Punctuation(BangEq), "!="),
            (Punctuation(Less), "<"),
            (Punctuation(GreaterEqual), ">="),
        ],
    );
    check(
        "! = < = = >",
        &[
            (Punctuation(Bang), "!"),
            (Whitespace, " "),
            (Punctuation(Eq), "="),
            (Whitespace, " "),
            (Punctuation(Less), "<"),
            (Whitespace, " "),
            (Punctuation(Eq), "="),
            (Whitespace, " "),
            (Punctuation(Eq), "="),
            (Whitespace, " "),
            (Punctuation(Greater), ">"),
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
        &[
            (Punctuation(Minus), "-"),
            (Int, "42"),
            (Punctuation(Plus), "+"),
            (Float, "3.5"),
        ],
    );
}

#[test]
fn decimal_point_requires_digits_on_both_sides() {
    check("42.", &[(Int, "42"), (Punctuation(Dot), ".")]);
    check(".5", &[(Punctuation(Dot), "."), (Int, "5")]);
    check(
        "1.2.3",
        &[(Float, "1.2"), (Punctuation(Dot), "."), (Int, "3")],
    );
    check(
        "1.value",
        &[(Int, "1"), (Punctuation(Dot), "."), (Identifier, "value")],
    );
}

#[test]
fn quoted_text_includes_delimiters_and_preserves_utf8_byte_offsets() {
    check(
        "\"\"\"if != 1\" \"café 🦀\"+x",
        &[
            (STRING, "\"\""),
            (STRING, "\"if != 1\""),
            (Whitespace, " "),
            (STRING, "\"café 🦀\""),
            (Punctuation(Plus), "+"),
            (Identifier, "x"),
        ],
    );
}

#[test]
fn escaped_quotes_backslashes_and_unicode_stay_in_one_token() {
    for literal in [
        r#""a\"b\\c\n\r\t""#,
        r#""ends in \\""#,
        r#""\u{0}\u{D7FF}\u{E000}\u{1f600}\u{10FFFF}""#,
    ] {
        check(
            &format!("{literal}+1"),
            &[(STRING, literal), (Punctuation(Plus), "+"), (Int, "1")],
        );
    }
}

#[test]
fn invalid_escapes_are_preserved_for_the_parser() {
    for escape in [
        r"\q",
        r"\é",
        r"\🦀",
        r"\u{}",
        r"\u{D800}",
        r"\u{DFFF}",
        r"\u{110000}",
        r"\u{0000000}",
        r"\u{12",
        r"\u",
    ] {
        let literal = format!("\"café{escape}\"");
        check(
            &format!("{literal}x"),
            &[(STRING, &literal), (Identifier, "x")],
        );
    }
}

#[test]
fn unterminated_strings_consume_the_remainder_even_after_an_escape() {
    for src in [
        "\"",
        "\"unfinished",
        "\"8 + true",
        "\"é",
        "\"\\",
        "\"a\\\"",
        "\"\\🦀",
    ] {
        check(src, &[(UNTERMINATED, src)]);
    }
}

#[test]
fn complete_function_preserves_every_byte_across_lines() {
    check(
        "module game.math\r\nfn positive(x: i32): bool => x>=0\n",
        &[
            (Identifier, "module"),
            (Whitespace, " "),
            (Identifier, "game"),
            (Punctuation(Dot), "."),
            (Identifier, "math"),
            (Newline, "\r\n"),
            (Identifier, "fn"),
            (Whitespace, " "),
            (Identifier, "positive"),
            (Punctuation(LParen), "("),
            (Identifier, "x"),
            (Punctuation(Colon), ":"),
            (Whitespace, " "),
            (Identifier, "i32"),
            (Punctuation(RParen), ")"),
            (Punctuation(Colon), ":"),
            (Whitespace, " "),
            (Identifier, "bool"),
            (Whitespace, " "),
            (Punctuation(FatArrow), "=>"),
            (Whitespace, " "),
            (Identifier, "x"),
            (Punctuation(GreaterEqual), ">="),
            (Int, "0"),
            (Newline, "\n"),
        ],
    );
}

#[test]
fn unsupported_characters_do_not_stall_the_lexer() {
    for invalid in ["@", "$", "é", "€", "🦀"] {
        check(
            &format!("{invalid}x"),
            &[(Unknown, invalid), (Identifier, "x")],
        );
    }
}

#[test]
fn malformed_input_keeps_byte_offsets_after_multibyte_characters() {
    check(
        "x 🦀\r\n  \"unfinished",
        &[
            (Identifier, "x"),
            (Whitespace, " "),
            (Unknown, "🦀"),
            (Newline, "\r\n"),
            (Whitespace, "  "),
            (UNTERMINATED, "\"unfinished"),
        ],
    );
}

#[test]
fn consecutive_unknown_characters_advance_one_scalar_at_a_time() {
    check("é@🦀", &[(Unknown, "é"), (Unknown, "@"), (Unknown, "🦀")]);
}

#[test]
fn carriage_return_only_pairs_with_an_immediately_following_line_feed() {
    check(
        "\r\r\n\n",
        &[(Newline, "\r"), (Newline, "\r\n"), (Newline, "\n")],
    );
}
