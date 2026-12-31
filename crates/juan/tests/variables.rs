use juan_lang::{Value, error::JuanError};
use juan_lexer::tokens::TokenKind;
use juan_parser::error::ParserError;
use juan_sema::error::SemaError;
use juan_vm::error::VMError;

mod common;
use common::run;

fn run_body(body: &str, return_type: &str) -> Result<Value, JuanError> {
    run(&format!(
        "module test\nfn main(): {return_type} {{\n{body}\n}}"
    ))
}

#[track_caller]
fn assert_i32(body: &str, expected: i32) {
    let value = run_body(body, "i32").unwrap_or_else(|e| panic!("{body}\n{e}"));
    assert_eq!(value, Value::I32(expected), "{body}");
}

#[test]
fn literal_initializers_preserve_type_and_value() {
    for (body, ty, expected) in [
        ("let x: i32 = 42\nx", "i32", Value::I32(42)),
        ("let flag: bool = true\nflag", "bool", Value::Bool(true)),
        ("let flag: bool = false\nflag", "bool", Value::Bool(false)),
    ] {
        let value = run_body(body, ty).unwrap_or_else(|e| panic!("{body}\n{e}"));
        assert_eq!(value, expected, "{body}");
    }
}

#[test]
fn inferred_locals_survive_shadowing_and_branch_selection() {
    for (flag, expected) in [("true", 42), ("false", 40)] {
        let body = format!(
            "let x = 20\nlet flag = {flag}\nlet y = if flag {{ let x = x + 2\nx }} else {{ x }}\nx + y"
        );
        assert_i32(&body, expected);
    }
}

#[test]
fn initializer_can_read_earlier_locals() {
    assert_i32(
        "let x: i32 = -3
         let y: i32 = x * 4
         let z: i32 = y - x
         z + y + x",
        -24,
    );
}

#[test]
fn repeated_reads_do_not_consume_a_local() {
    assert_i32("let x: i32 = 5\nx\nx * x + x", 30);
}

#[test]
fn similar_names_are_distinct() {
    assert_i32(
        "let x: i32 = 1
         let X: i32 = 2
         let x_2: i32 = 3
         let letter: i32 = 4
         x * 1000 + X * 100 + x_2 * 10 + letter",
        1234,
    );
}

#[test]
fn comparison_result_can_control_a_branch() {
    assert_i32(
        "let n: i32 = 7
         let small: bool = n < 5
         if !small { n } else { 0 }",
        7,
    );
}

#[test]
fn initializer_can_span_lines_inside_parentheses() {
    assert_i32("let n: i32 = (\n 2\n + 3 * 4\n)\nn", 14);
}

#[test]
fn declaration_accepts_crlf_and_blank_lines() {
    assert_i32("let x:i32=2\r\n\r\nlet y:i32=x+1\r\ny", 3);
}

#[test]
fn unused_initializer_still_runs() {
    let result = run_body("let unused: i32 = 1 / 0\n42", "i32");
    assert!(matches!(
        result,
        Err(JuanError::VM(VMError::DivisionByZero))
    ));
}

#[test]
fn local_indices_survive_the_u8_boundary() {
    use std::fmt::Write;

    let mut body = String::with_capacity(4096);
    for i in 0..255 {
        writeln!(body, "let v{i}:i32=1").unwrap();
    }
    body.push_str("let v255:i32=2\nlet v256:i32=3\nv0 * 100 + v255 * 10 + v256");
    assert_i32(&body, 123);
}

#[test]
fn duplicate_variable_is_rejected() {
    let source = r#"
        module test

        fn main(): i32 {
            let x: i32 = 10
            let x: i32 = 20
            x
        }
    "#;
    let offset = source.rfind("let x").unwrap() + "let ".len();
    let err = common::sema_error(source, offset, "x");
    assert!(matches!(err, SemaError::DuplicateVariableName(s) if s == "x"));
}

#[test]
fn reads_require_an_existing_binding() {
    for (body, needle, expected) in [
        ("missing", "missing", "missing"),
        ("let x: i32 = x + 1\nx", "= x + 1", "x"),
        ("let x: i32 = y\nlet y: i32 = 2\nx", "= y", "y"),
    ] {
        let source = format!("module test\nfn main(): i32 {{\n{body}\n}}");
        let match_start = source.find(needle).unwrap();
        let offset = match_start + needle.find(expected).unwrap();
        let err = common::sema_error(&source, offset, expected);
        match err {
            SemaError::UndefinedVariable(name) => assert_eq!(name, expected, "{body}"),
            other => panic!("{body}\nexpected unknown identifier {expected}, got {other:?}"),
        }
    }
}

#[test]
fn malformed_declarations_report_the_unexpected_and_required_tokens() {
    use TokenKind::{Colon, Eq, Identifier, If, Int, True};
    for (body, text, found, required) in [
        ("let : i32 = 1\n0", ":", Colon, Identifier),
        ("let true: i32 = 1\n0", "true", True, Identifier),
        ("let if: i32 = 1\n0", "if", If, Identifier),
        ("let 123: i32 = 1\n0", "123", Int, Identifier),
        ("let x: = 1\nx", "=", Eq, Identifier),
        ("let x: i32 1\nx", "1", Int, Eq),
    ] {
        let source = format!("module test\nfn main(): i32 {{\n{body}\n}}");
        let offset = source.find(body).unwrap() + body.find(text).unwrap();
        match common::parser_error(&source, offset, text) {
            ParserError::ExpectedToken {
                found: actual,
                expected,
            } => assert_eq!((actual, expected), (found, required), "{body}"),
            other => panic!("{body}\nexpected token mismatch, got {other:?}"),
        }
    }
}

#[test]
fn missing_initializer_is_rejected() {
    let source = "module test\nfn main(): i32 { let x: i32 = }";
    assert!(matches!(
        common::parser_error(source, source.find('}').unwrap(), "}"),
        ParserError::MissingInitializer
    ));
}

#[test]
fn adjacent_declarations_need_a_separator() {
    let source = "module test\nfn main(): i32 { let x: i32 = 1 let y: i32 = 2\ny }";
    assert!(matches!(
        common::parser_error(source, source.rfind("let").unwrap(), "let"),
        ParserError::ExpectedOneOf {
            found: TokenKind::Let,
            ..
        }
    ));
}
