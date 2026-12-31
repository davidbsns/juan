mod common;

use common::run;
use juan_compiler::error::CompilerError;
use juan_lang::{Value, error::JuanError};
use juan_vm::error::VMError;

fn eval(expr: &str) -> Result<Value, JuanError> {
    run(&format!("module test\nfn main(): i32 => {expr}"))
}

#[track_caller]
fn check(expr: &str, expected: i32) {
    assert_eq!(eval(expr).unwrap(), Value::I32(expected), "{expr}");
}

#[test]
fn multiplication_division_and_remainder_bind_before_addition() {
    check("2 + 3 * 4", 14);
    check("20 - 12 / 3 + 8 % 3", 18);
    check("7 * 6 - 4 * 5", 22);
}

#[test]
fn parentheses_override_precedence() {
    check("(2 + 3) * 4", 20);
    check("((8 + 4) / (5 - 2)) * 2", 8);
}

#[test]
fn equal_precedence_operators_associate_left() {
    check("20 - 6 - 4", 10);
    check("36 / 6 / 2", 3);
    check("20 / 3 * 2", 12);
    check("23 % 7 * 3", 6);
}

#[test]
fn unary_negation_binds_tightly_and_nests() {
    check("-2 + 3", 1);
    check("-(2 + 3) * -4", 20);
    check("-(-(-7))", -7);
    check("1 - -2", 3);
}

#[test]
fn division_truncates_toward_zero_and_remainder_follows_dividend() {
    check("-7 / 3", -2);
    check("7 / -3", -2);
    check("-7 / -3", 2);
    check("-7 % 3", -1);
    check("7 % -3", 1);
    check("-7 % -3", -1);
}

#[test]
fn expression_continues_after_an_operator() {
    check("10 +\n  2 *\n  3", 16);
}

#[test]
fn signed_boundaries_are_representable() {
    check("2147483646 + 1", i32::MAX);
    check("-2147483647 - 1", i32::MIN);
}

#[test]
fn binary_overflow_reports_both_operands_and_the_operator() {
    for (expr, left, right, op) in [
        ("2147483647 + 1", i32::MAX, 1, '+'),
        ("(-2147483647 - 1) - 1", i32::MIN, 1, '-'),
        ("65536 * 65536", 65536, 65536, '*'),
        ("(-2147483647 - 1) / -1", i32::MIN, -1, '/'),
        ("(-2147483647 - 1) % -1", i32::MIN, -1, '%'),
    ] {
        match eval(expr) {
            Err(JuanError::VM(VMError::IntegerOverflow {
                lhs: a,
                rhs: b,
                op_char: operator,
            })) => {
                assert_eq!((a, b, operator), (left, right, op), "{expr}")
            }
            other => panic!("{expr}: expected integer overflow, got {other:?}"),
        }
    }
}

#[test]
fn negating_i32_min_overflows() {
    assert!(matches!(
        eval("-(-2147483647 - 1)"),
        Err(JuanError::VM(VMError::UnaryIntegerOverflow {
            operand: i32::MIN,
            op_char: '-'
        }))
    ));
}

#[test]
fn computed_zero_divisor_is_rejected() {
    assert!(matches!(
        eval("42 / (3 - 3)"),
        Err(JuanError::VM(VMError::DivisionByZero))
    ));
}

#[test]
fn zero_remainder_divisor_has_its_own_error() {
    assert!(matches!(
        eval("0 % 0"),
        Err(JuanError::VM(VMError::RemainderByZero))
    ));
}

#[test]
fn negation_accepts_a_grouped_signed_minimum_magnitude() {
    check("-(2147483648)", i32::MIN);
}

#[test]
fn signed_minimum_literal_is_emitted_without_overflowing_negation() {
    check("-2147483648", i32::MIN);
    assert!(matches!(
        eval("--2147483648"),
        Err(JuanError::VM(VMError::UnaryIntegerOverflow { .. }))
    ));
}

#[test]
fn wider_integers_cannot_silently_truncate_in_bytecode() {
    for src in [
        "module test\nfn main(): i64 => 4294967296",
        "module test\nfn main() { f(4294967296) }\nfn f(n: i64) {}",
        "module test\nfn main() { let n: u64 = 4294967296 }",
    ] {
        let Err(JuanError::Compiler(err)) = juan_lang::compile(src) else {
            panic!("expected a compiler error for {src}");
        };
        assert!(matches!(err.kind, CompilerError::UnsupportedType(_)));
        let diagnostic = err.into_diagnostic();
        assert_eq!(diagnostic.code, Some("E0301"));
        assert_eq!(
            diagnostic.primary_span.text(src),
            if src.contains("u64") { "u64" } else { "i64" }
        );
    }
}
