mod common;

use common::run;
use juan_lang::{Value, error::JuanError};
use juan_lexer::tokens::TokenKind;
use juan_parser::error::ParserError;
use juan_sema::error::SemaError;
use juan_vm::error::VMError;

#[test]
fn multiline_function_body_and_initializer_stop_at_the_next_statement() {
    let src = "module test
        fn double(
            n: i32,
        ): i32 =>
            n * 2
        fn main(): i32 {
            let x: i32 =
                double(
                    21,
                )
            -((x))
        }";
    for source in [src.to_owned(), src.replace('\n', "\r\n")] {
        assert_eq!(run(&source).unwrap(), Value::I32(-42));
    }
}

#[test]
fn grouped_callee_resolves_to_the_underlying_function() {
    let src = "module test
        fn identity(n: i32): i32 => n
        fn main(): i32 => ((identity))(42)";
    assert_eq!(run(src).unwrap(), Value::I32(42));
}

#[test]
fn main_can_call_a_later_definition() {
    let source = "module test
        fn main(): i32 => answer()
        fn answer(): i32 { 42 }";
    assert_eq!(run(source).unwrap(), Value::I32(42));
}

#[test]
fn argument_order_and_pending_operands_survive_nested_calls() {
    let source = "module test
        fn sub(a: i32, b: i32): i32 => a - b
        fn main(): i32 {
            100 + sub(sub(20, 3), sub(9, 4)) * 2
        }";
    assert_eq!(run(source).unwrap(), Value::I32(124));
}

#[test]
fn arguments_can_mix_types_and_control_flow() {
    let source = "module test
        fn choose(a: i32, flag: bool, b: i32): i32 {
            if flag { a } else { b }
        }
        fn main(): i32 {
            choose(
                if true { 7 } else { 8 },
                3 > 4,
                5 + 6
            )
        }";
    assert_eq!(run(source).unwrap(), Value::I32(11));
}

#[test]
fn successive_calls_do_not_leave_arguments_on_the_stack() {
    let source = "module test
        fn consume(x: i32) { let copy: i32 = x }
        fn id(x: i32): i32 => x
        fn main(): i32 {
            consume(3)
            id(1)
            consume(2)
            id(42)
        }";
    assert_eq!(run(source).unwrap(), Value::I32(42));
}

#[test]
fn factorial_preserves_pending_multiplication() {
    let source = "module test
        fn factorial(n: i32): i32 {
            if n <= 1 { 1 } else { n * factorial(n - 1) }
        }
        fn main(): i32 => factorial(6)";
    assert_eq!(run(source).unwrap(), Value::I32(720));
}

#[test]
fn recursive_calls_can_branch_twice() {
    let source = "module test
        fn fib(n: i32): i32 {
            if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
        }
        fn main(): i32 => fib(10)";
    assert_eq!(run(source).unwrap(), Value::I32(55));
}

#[test]
fn mutually_recursive_functions_resolve_in_both_directions() {
    let source = "module test
        fn even(n: i32): bool => if n == 0 { true } else { odd(n - 1) }
        fn odd(n: i32): bool => if n == 0 { false } else { even(n - 1) }
        fn main(): bool => even(8) != odd(8)";
    assert_eq!(run(source).unwrap(), Value::Bool(true));
}

#[test]
fn argument_errors_propagate_even_when_parameter_is_unused() {
    let source = "module test
        fn ignore(x: i32): i32 => 0
        fn main(): i32 => ignore(1 / 0)";
    assert!(matches!(
        run(source),
        Err(JuanError::VM(VMError::DivisionByZero))
    ));
}

#[test]
fn unknown_callee_reports_its_name() {
    let source = "module test\nfn main(): i32 => missing(1)";
    let offset = source.find("missing").unwrap();
    let err = common::sema_error(source, offset, "missing");
    assert!(matches!(err, SemaError::UnknownFunction(name) if name == "missing"));
}

#[test]
fn arity_errors_report_expected_and_actual_counts() {
    for (args, actual) in [("", 0), ("1", 1), ("1,2,3", 3)] {
        let source = format!(
            "module test\nfn add(x: i32, y: i32): i32 => x + y\nfn main(): i32 => add({args})"
        );
        let offset = source.rfind("add(").unwrap();
        let err = common::sema_error(&source, offset, "add");
        match err {
            SemaError::ArgumentCountMismatch {
                name,
                expected,
                actual: got,
            } => assert_eq!((name.as_str(), expected, got), ("add", 2, actual)),
            other => panic!("add({args}): expected arity error, got {other:?}"),
        }
    }
}

#[test]
fn duplicate_function_names_are_rejected() {
    let source = "module test\nfn main(): i32 => 1\nfn main(): i32 => 2";
    let offset = source.rfind("main").unwrap();
    let err = common::sema_error(source, offset, "main");
    assert!(matches!(err, SemaError::DuplicateFunctionName(name) if name == "main"));
}

#[test]
fn duplicate_parameters_are_rejected() {
    let source = "module test\nfn f(x: i32, x: bool): i32 => 0\nfn main() {}";
    let offset = source.find("x: bool").unwrap();
    let err = common::sema_error(source, offset, "x");
    assert!(matches!(err, SemaError::DuplicateParameterName(name) if name == "x"));
}

#[test]
fn unknown_types_are_rejected_in_unused_signatures() {
    for signature in ["fn f(x: Mystery) {}", "fn f(): Mystery => 1"] {
        let source = format!("module test\n{signature}\nfn main() {{}}");
        let offset = source.find("Mystery").unwrap();
        let err = common::sema_error(&source, offset, "Mystery");
        assert!(matches!(err, SemaError::UnknownType(name) if name == "Mystery"));
    }
}

#[test]
fn parameters_locals_and_callers_have_independent_slots() {
    let source = "module test
        fn combine(x: i32, y: i32): i32 {
            let z: i32 = x * y
            z + x - y
        }
        fn main(): i32 {
            let x: i32 = 5
            let y: i32 = 3
            let z: i32 = combine(x, y)
            z + combine(y, x) + x
        }";
    assert_eq!(run(source).unwrap(), Value::I32(35));
}

#[test]
fn recursive_calls_preserve_each_frames_locals() {
    let source = "module test
        fn sum(n: i32): i32 {
            let saved: i32 = n
            if n == 0 { 0 } else { sum(n - 1) + saved }
        }
        fn main(): i32 => sum(5)";
    assert_eq!(run(source).unwrap(), Value::I32(15));
}

#[test]
fn top_level_statement_requires_a_declaration() {
    let source = "module test\nlet x: i32 = 1";
    assert!(matches!(
        common::parser_error(source, source.find("let").unwrap(), "let"),
        ParserError::ExpectedDeclaration {
            found: TokenKind::Let
        }
    ));
}

#[test]
fn missing_parenthesis_identifies_the_innermost_open_list_or_group() {
    for line in [
        "fn main(",
        "fn main(x: i32",
        "fn main(): i32 => f(1",
        "fn main(): i32 { f( }",
        "fn main(): i32 => f((2",
    ] {
        let source = format!("module test\n{line}");
        let found = if line.ends_with('}') { "}" } else { "" };
        match common::parser_error(&source, source.len() - found.len(), found) {
            ParserError::UnclosedDelimiter {
                opening,
                expected: TokenKind::RParen,
            } => {
                let start = source.rfind('(').unwrap();
                assert_eq!(opening.range(), start..start + 1);
            }
            other => panic!("{line}: {other:?}"),
        }
    }
}
