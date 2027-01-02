mod common;

use common::run;
use juan_compiler::error::CompilerError;
use juan_lang::{Value, error::JuanError};
use juan_sema::error::SemaError;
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
                lhs: Value::I32(a),
                rhs: Value::I32(b),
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
            operand: Value::I32(i32::MIN),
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
fn inferred_unsigned_locals_reject_negation_at_the_initializer() {
    for ty in ["u8", "u16", "u32", "u64"] {
        let src = format!("module test\nfn main(): {ty} {{\nlet x = -1\nx\n}}");
        let Err(JuanError::Sema(err)) = juan_lang::compile(&src) else {
            panic!("expected unsigned negation to fail for {ty}");
        };
        assert!(
            matches!(&err.kind, SemaError::InvalidUnaryOperator { ty: found, .. }
            if found.to_string() == ty),
            "{err:?}"
        );
        let diagnostic = err.into_diagnostic();
        assert_eq!(diagnostic.code, Some("E0211"));
        assert_eq!(diagnostic.primary_span.text(&src), "-1");
    }
}

#[test]
fn integer_limits_survive_inference_calls_and_checked_arithmetic() {
    for (ty, min, max, one) in [
        ("i8", Value::I8(i8::MIN), Value::I8(i8::MAX), Value::I8(1)),
        (
            "i16",
            Value::I16(i16::MIN),
            Value::I16(i16::MAX),
            Value::I16(1),
        ),
        (
            "i32",
            Value::I32(i32::MIN),
            Value::I32(i32::MAX),
            Value::I32(1),
        ),
        (
            "i64",
            Value::I64(i64::MIN),
            Value::I64(i64::MAX),
            Value::I64(1),
        ),
        ("u8", Value::U8(0), Value::U8(u8::MAX), Value::U8(1)),
        ("u16", Value::U16(0), Value::U16(u16::MAX), Value::U16(1)),
        ("u32", Value::U32(0), Value::U32(u32::MAX), Value::U32(1)),
        ("u64", Value::U64(0), Value::U64(u64::MAX), Value::U64(1)),
    ] {
        for (limit, op) in [(min, '-'), (max, '+')] {
            let src = format!(
                "module test\nfn main(): {ty} {{\nlet x = {limit}\nid(x)\n}}\nfn id(n: {ty}): {ty} => n"
            );
            assert_eq!(run(&src).unwrap(), limit, "{src}");

            let src = format!("module test\nfn main(): {ty} => {limit} {op} 1");
            match run(&src) {
                Err(JuanError::VM(VMError::IntegerOverflow { lhs, rhs, op_char })) => {
                    assert_eq!((lhs, rhs, op_char), (limit, one, op), "{src}")
                }
                other => panic!("{src}: expected overflow, got {other:?}"),
            }
        }
    }
}

#[test]
fn out_of_range_literals_fail_before_bytecode_emission() {
    for (ty, literal) in [
        ("i8", "-129"),
        ("i8", "128"),
        ("u8", "256"),
        ("i16", "-32769"),
        ("i16", "32768"),
        ("u16", "65536"),
        ("i32", "-2147483649"),
        ("i32", "2147483648"),
        ("u32", "4294967296"),
        ("i64", "-9223372036854775809"),
        ("i64", "9223372036854775808"),
        ("u64", "18446744073709551616"),
    ] {
        let src = format!("module test\nfn main(): {ty} => {literal}");
        let err = common::sema_error(&src, src.len() - literal.len(), literal);
        assert!(
            matches!(err, SemaError::IntegerOutOfRange { ty: found }
            if found.to_string() == ty),
            "{src}: {err:?}"
        );
    }
}

#[test]
fn unsupported_integers_are_rejected_at_the_type_annotation() {
    for (src, ty) in [
        ("module test\nfn main(): i128 => 4294967296", "i128"),
        (
            "module test\nfn main() { f(4294967296) }\nfn f(n: i128) {}",
            "i128",
        ),
        (
            "module test\nfn main() { let n: u128 = 4294967296 }",
            "u128",
        ),
        ("module test\nfn main(): usize => 0", "usize"),
        ("module test\nfn main(): isize => 0", "isize"),
    ] {
        let Err(JuanError::Compiler(err)) = juan_lang::compile(src) else {
            panic!("expected a compiler error for {src}");
        };
        assert!(matches!(err.kind, CompilerError::UnsupportedType(_)));
        let diagnostic = err.into_diagnostic();
        assert_eq!(diagnostic.code, Some("E0301"));
        assert_eq!(diagnostic.primary_span.text(src), ty);
    }
}
