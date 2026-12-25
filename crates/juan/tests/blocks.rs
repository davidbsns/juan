mod common;

use common::run;
use juan_lang::{Value, error::JuanError};
use juan_lexer::tokens::TokenKind;
use juan_parser::error::ParserError;
use juan_vm::error::VMError;

#[test]
fn empty_blocks_return_unit() {
    for body in ["", "\n\n", "{}", "{ { } }"] {
        let src = format!("module test\nfn main() {{ {body} }}");
        assert_eq!(run(&src).unwrap(), Value::Unit);
    }
}

#[test]
fn last_expression_wins_even_with_trailing_blank_lines() {
    let src = "module test\nfn main(): i32 { 1\nfalse\n42\n\n }";
    assert_eq!(run(src).unwrap(), Value::I32(42));
}

#[test]
fn discarded_expressions_still_execute() {
    let src = "module test\nfn main(): i32 { { 1 / 0 }\n42 }";
    assert!(matches!(
        run(src),
        Err(JuanError::VM(VMError::DivisionByZero))
    ));
}

#[test]
fn nested_blocks_propagate_the_innermost_result() {
    let src = "module test\nfn main(): bool { 1\n{ 2\n{ 3\nfalse } } }";
    assert_eq!(run(src).unwrap(), Value::Bool(false));
}

#[test]
fn two_blocks_can_be_operands() {
    let src = "module test\nfn main(): i32 { { 1\n10 + 20 } * { 5 - 2 } }";
    assert_eq!(run(src).unwrap(), Value::I32(90));
}

#[test]
fn blocks_inside_arguments_keep_statement_boundaries() {
    let src = "module test
        fn sub(a: i32, b: i32): i32 => a - b
        fn main(): i32 => sub({ 100
            -3 }, { 1
            2 })";
    assert_eq!(run(src).unwrap(), Value::I32(-5));
}

#[test]
fn block_can_compute_a_condition() {
    let src = "module test
        fn main(): i32 {
            if { let x: i32 = 2
                 x > 1 } { 10 } else { 20 }
        }";
    assert_eq!(run(src).unwrap(), Value::I32(10));
}

#[test]
fn unclosed_block_points_to_the_unmatched_opening_brace() {
    for suffix in ["", "\n", ")"] {
        let source = format!("module test\nfn main(): i32 {{ {{ 42 }}{suffix}");
        let found = if suffix == ")" { ")" } else { "" };
        let offset = source.find('{').unwrap();
        match common::parser_error(&source, source.len() - found.len(), found) {
            ParserError::UnclosedDelimiter {
                opening,
                expected: TokenKind::RBrace,
            } => assert_eq!(opening.range(), offset..offset + 1),
            other => panic!("{source}: {other:?}"),
        }
    }
}

#[test]
fn adjacent_expressions_require_a_newline() {
    let source = "module test\nfn main(): i32 { 1 2 }";
    assert!(
        matches!(common::parser_error(source, source.rfind('2').unwrap(), "2"),
            ParserError::ExpectedOneOf {found: TokenKind::Int, expected}
            if expected.contains(&TokenKind::Newline) && expected.contains(&TokenKind::RBrace)
        )
    );
}

#[test]
fn missing_operand_reports_expected_expression() {
    let source = "module test\nfn main(): i32 { 1 + }";
    assert!(matches!(
        common::parser_error(source, source.find('}').unwrap(), "}"),
        ParserError::ExpectedExpression {
            found: TokenKind::RBrace
        }
    ));
}

#[test]
fn trailing_declaration_returns_unit() {
    let source = "module test\nfn main() { 42\nlet x: i32 = 7 }";
    assert_eq!(run(source).unwrap(), Value::Unit);
}

#[test]
fn locals_inside_an_operand_preserve_pending_values() {
    let source = "module test\nfn main(): i32 { let a: i32 = 40\na + { let b: i32 = 2\nb } }";
    assert_eq!(run(source).unwrap(), Value::I32(42));
}
