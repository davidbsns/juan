mod common;

use common::run;
use juan_lang::Value;
use juan_parser::error::ParserError;

#[track_caller]
fn check(expr: impl std::fmt::Display, expected: bool) {
    let source = format!("module test\nfn main(): bool => {expr}");
    assert_eq!(run(&source).unwrap(), Value::Bool(expected), "{expr}");
}

#[test]
fn boolean_literals_survive_return() {
    check("true", true);
    check("false", false);
}

#[test]
fn logical_not_can_be_nested() {
    check("!false", true);
    check("!true", false);
    check("!!true", true);
    check("!!!true", false);
}

#[test]
fn boolean_equality_truth_table() {
    for a in [false, true] {
        for b in [false, true] {
            check(format_args!("{a} == {b}"), a == b);
            check(format_args!("{a} != {b}"), a != b);
        }
    }
}

#[test]
fn all_comparisons_handle_less_equal_and_greater_operands() {
    for (a, b) in [(-1, 0), (0, 0), (1, 0), (-4, -4), (-3, -9)] {
        for (op, expected) in [
            ("<", a < b),
            ("<=", a <= b),
            (">", a > b),
            (">=", a >= b),
            ("==", a == b),
            ("!=", a != b),
        ] {
            check(format_args!("{a} {op} {b}"), expected);
        }
    }
}

#[test]
fn equality_executes_value_blocks_on_either_side() {
    for (block, expected) in [
        ("{ 1 }", true),
        ("{ let n = 1\nn }", true),
        ("{ let n: i32 = 1\nn + 1 }", false),
        ("{ if true { 1 } else { 2 } }", true),
    ] {
        check(format_args!("1 == {block}"), expected);
        check(format_args!("{block} == 1"), expected);
    }
}

#[test]
fn arithmetic_binds_before_comparisons() {
    check("1 + 2 * 3 == 14 / 2", true);
    check("9 - 4 < 2 * 2", false);
    check("-3 * 4 <= -11", true);
}

#[test]
fn negation_of_a_grouped_comparison() {
    check("!(2 >= 3)", true);
    check("!(1 + 1 == 2)", false);
}

#[test]
fn parenthesized_comparisons_can_be_compared() {
    check("((1 < 5) == (5 >= 3)) != !true", true);
    check("(3 < 2) != (4 == 5)", false);
}

#[test]
fn unparenthesized_comparisons_cannot_chain() {
    for (expr, first, second) in [
        ("1 < 2 < 3", "<", "<"),
        ("1 >= 2 != 3", ">=", "!="),
        ("1 == 2 <= 3", "==", "<="),
    ] {
        let source = format!("module test\nfn main(): bool {{ {expr} }}");
        let offset = source.rfind(second).unwrap();
        match common::parser_error(&source, offset, second) {
            ParserError::ChainedComparison { previous } => {
                let start = source.find(first).unwrap();
                assert_eq!(previous.range(), start..start + first.len());
            }
            other => panic!("{expr}: {other:?}"),
        }
    }
}
