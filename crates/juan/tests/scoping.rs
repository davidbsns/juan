mod common;

use common::run;
use juan_lang::Value;
use juan_sema::error::SemaError;

#[track_caller]
fn assert_hidden(source: &str, expected: &str) {
    let offset = source.rfind(expected).unwrap();
    let err = common::sema_error(source, offset, expected);
    match err {
        SemaError::UndefinedVariable(name) => assert_eq!(name, expected, "{source}"),
        other => panic!("{source}\nexpected {expected} to be out of scope, got {other:?}"),
    }
}

#[track_caller]
fn assert_i32(body: &str, expected: i32) {
    let source = format!("module test\nfn main(): i32 {{\n{body}\n}}");
    let value = run(&source).unwrap_or_else(|e| panic!("{source}\n{e}"));
    assert_eq!(value, Value::I32(expected), "{source}");
}

#[test]
fn inferred_and_annotated_bindings_can_shadow_each_other() {
    for (outer, inner) in [("x", "x: bool"), ("x: i32", "x")] {
        let body = format!(
            "let {outer} = 40
            let delta = {{
                let {inner} = x == 40
                if x {{ 2 }} else {{ 0 }}
            }}
            x + delta"
        );
        assert_i32(&body, 42);
    }
}

#[test]
fn lookup_crosses_multiple_intermediate_scopes() {
    let src = "module test
        fn main(): i32 {
            let x: i32 = 10
            { let y: i32 = 20
              { let z: i32 = 30
                { x + y + z } } }
        }";
    assert_eq!(run(src).unwrap(), Value::I32(60));
}

#[test]
fn use_before_inner_shadow_still_sees_outer_binding() {
    let src = "module test
        fn main(): i32 {
            let x: i32 = 2
            { let before: i32 = x
              let x: i32 = 9
              before * 10 + x }
        }";
    assert_eq!(run(src).unwrap(), Value::I32(29));
}

#[test]
fn sibling_branch_sees_outer_binding_after_shadowed_then() {
    let src = "module test
        fn main(): i32 {
            let x: i32 = 7
            if false { let x: i32 = 99
                       x } else { x }
        }";
    assert_eq!(run(src).unwrap(), Value::I32(7));
}

#[test]
fn argument_blocks_restore_binding_before_the_next_argument() {
    let src = "module test
        fn sub(a: i32, b: i32): i32 => a - b
        fn main(): i32 {
            let x: i32 = 3
            sub({ let x: i32 = 10
                  x }, x)
        }";
    assert_eq!(run(src).unwrap(), Value::I32(7));
}

#[test]
fn sibling_block_cannot_see_previous_siblings_locals() {
    assert_hidden(
        "module test\nfn main(): i32 { { let x: i32 = 1 }\n{ x } }",
        "x",
    );
}

#[test]
fn condition_block_local_is_hidden_from_branch() {
    assert_hidden(
        "module test\nfn main(): i32 { if { let n: i32 = 2\nn > 0 } { n } else { 0 } }",
        "n",
    );
}

#[test]
fn callee_cannot_capture_caller_local() {
    assert_hidden(
        "module test\nfn main(): i32 { let x: i32 = 1\nread() }\nfn read(): i32 => x",
        "x",
    );
}

#[test]
fn parameter_does_not_escape_to_another_function() {
    assert_hidden(
        "module test\nfn f(arg: i32): i32 => arg\nfn main(): i32 => arg",
        "arg",
    );
}

#[test]
fn nested_initializer_returns_its_tail_and_restores_outer_binding() {
    assert_i32(
        "let x: i32 = 10
         let y: i32 = {
             let x: i32 = 20
             x + 5
         }
         x + y",
        35,
    );
}

#[test]
fn shadow_initializer_reads_outer_binding() {
    assert_i32(
        "let x: i32 = 7
         {
             let x: i32 = x + 1
             x
         }",
        8,
    );
}

#[test]
fn lookup_uses_nearest_binding_at_each_depth() {
    assert_i32(
        "let x: i32 = 1
         let y: i32 = {
             let x: i32 = 2
             let z: i32 = {
                 let x: i32 = 3
                 x
             }
             x * 10 + z
         }
         x * 100 + y",
        123,
    );
}

#[test]
fn shadow_can_have_a_different_type() {
    assert_i32(
        "let x: i32 = 9
         let flag: bool = {
             let x: bool = true
             x
         }
         if flag { x } else { 0 }",
        9,
    );
}

#[test]
fn sibling_blocks_can_reuse_names() {
    assert_i32(
        "let a: i32 = {
             let x: i32 = 6
             x
         }
         let b: i32 = {
             let x: i32 = 2
             x
         }
         a - b",
        4,
    );
}

#[test]
fn binding_can_be_declared_after_an_inner_scope_ends() {
    assert_i32("{ let x: i32 = 1 }\nlet x: i32 = 2\nx", 2);
}

#[test]
fn branches_can_reuse_names_and_initialize_a_local() {
    for (condition, expected) in [(true, 13), (false, 17)] {
        let body = format!(
            "let flag: bool = {condition}
             let x: i32 = 10
             let y: i32 = if flag {{
                 let x: i32 = 3
                 x
             }} else {{
                 let x: i32 = 7
                 x
             }}
             x + y"
        );
        assert_i32(&body, expected);
    }
}

#[test]
fn nested_block_can_shadow_a_parameter() {
    let source = "module test
        fn f(n: i32): i32 {
            let m: i32 = {
                let n: i32 = n + 1
                n
            }
            n * 10 + m
        }
        fn main(): i32 => f(4)";
    assert_eq!(run(source).unwrap(), Value::I32(45));
}

#[test]
fn block_bindings_do_not_escape_their_scope() {
    for (body, name) in [
        ("{ let hidden: i32 = 7 }\nhidden", "hidden"),
        ("let x: i32 = { let y: i32 = 2\ny }\ny", "y"),
        ("if true { let x: i32 = 3\nx } else { x }", "x"),
        ("if true { let x: i32 = 3 }\nx", "x"),
    ] {
        assert_hidden(&format!("module test\nfn main(): i32 {{\n{body}\n}}"), name);
    }
}

#[test]
fn function_cannot_read_another_functions_local() {
    let source = "module test
        fn first(): i32 { let secret: i32 = 7\nsecret }
        fn main(): i32 { secret }";
    assert_hidden(source, "secret");
}

#[test]
fn duplicate_checks_apply_to_each_scope_independently() {
    for body in [
        "let x: i32 = 1
         {
             let x: i32 = 2
             let x: bool = true
             0
         }",
        "let x: i32 = 1\n{ let x: i32 = 2 }\nlet x: i32 = 3\nx",
    ] {
        let source = format!("module test\nfn main(): i32 {{\n{body}\n}}");
        let offset = source.rfind("let x").unwrap() + "let ".len();
        let err = common::sema_error(&source, offset, "x");
        match err {
            SemaError::DuplicateVariableName(name) => assert_eq!(name, "x", "{body}"),
            other => panic!("{body}\nexpected duplicate variable x, got {other:?}"),
        }
    }
}
