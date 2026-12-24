mod common;

use common::run;
use juan_lang::Value;

#[track_caller]
fn check(expr: &str, expected: i32) {
    let source = format!("module test\nfn main(): i32 {{ {expr} }}");
    assert_eq!(run(&source).unwrap(), Value::I32(expected), "{expr}");
}

#[test]
fn each_condition_selects_the_correct_branch() {
    check("if true { 11 } else { 22 }", 11);
    check("if false { 11 } else { 22 }", 22);
}

#[test]
fn false_branch_can_return_false() {
    let src = "module test\nfn main(): bool { if 4 == 3 { true } else { false } }";
    assert_eq!(run(src).unwrap(), Value::Bool(false));
}

#[test]
fn unselected_branch_never_executes() {
    check("if true { 5 } else { 1 / 0 }", 5);
    check("if false { 1 % 0 } else { 6 }", 6);
}

#[test]
fn else_if_selects_first_matching_branch_or_fallback() {
    for (n, expected) in [(-2, 1), (0, 2), (5, 3), (10, 4)] {
        check(
            &format!(
                "if {n} < 0 {{ 1 }} else if {n} == 0 {{ 2 }} else if {n} < 10 {{ 3 }} else {{ 4 }}"
            ),
            expected,
        );
    }
}

#[test]
fn else_if_condition_is_lazy() {
    check("if true { 1 } else if 1 / 0 == 0 { 2 } else { 3 }", 1);
}

#[test]
fn nested_branches_jump_to_the_correct_end() {
    check("if true { if false { 1 } else { 2 } } else { 3 }", 2);
    check("if false { 1 } else { if true { 2 } else { 3 } }", 2);
}

#[test]
fn conditional_can_itself_be_a_condition() {
    check("if (if true { false } else { true }) { 1 } else { 2 }", 2);
}

#[test]
fn conditional_preserves_surrounding_arithmetic() {
    check("10 + if false { 1 } else { 2 } * 3", 16);
    check(
        "(if true { 8 } else { 4 }) / (if false { 1 } else { 2 })",
        4,
    );
}

#[test]
fn if_without_else_can_be_discarded_on_either_path() {
    check("if false { 1 / 0 }\n42", 42);
    check("if true { 7 }\n42", 42);
}

#[test]
fn empty_branches_return_unit() {
    for flag in [true, false] {
        let src = format!("module test\nfn main() {{ if {flag} {{}} else {{}} }}");
        assert_eq!(run(&src).unwrap(), Value::Unit);
    }
}

#[test]
fn unselected_initializer_is_skipped() {
    check(
        "let x: i32 = if false {
             let bad: i32 = 1 / 0
             bad
         } else { 42 }
         x",
        42,
    );
}
