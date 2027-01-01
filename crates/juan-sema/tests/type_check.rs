use juan_ast::{Expr, Literal};
use juan_lexer::Lexer;
use juan_parser::Parser;
use juan_sema::{SemanticModule, analyzer::Analyzer};
use juan_span::Interner;
use juan_types::{IntType, TypeKind};

#[track_caller]
fn check(src: &str, verify: impl FnOnce(&SemanticModule<'_>)) {
    let mut lexer = Lexer::new(src);
    let mut interner = Interner::new();
    let ast = Parser::new(&mut lexer, &mut interner)
        .unwrap()
        .parse()
        .unwrap();
    let module = Analyzer::new(&ast, &mut interner)
        .analyze()
        .unwrap_or_else(|err| panic!("{src}: {err}"));
    verify(&module);
}

#[track_caller]
fn reject(src: &str, code: &str, target: &str) -> String {
    let mut lexer = Lexer::new(src);
    let mut interner = Interner::new();
    let ast = Parser::new(&mut lexer, &mut interner)
        .unwrap()
        .parse()
        .unwrap();
    let err = Analyzer::new(&ast, &mut interner)
        .analyze()
        .err()
        .unwrap_or_else(|| panic!("accepted {src}"));
    let diagnostic = err.into_diagnostic();
    assert_eq!(diagnostic.code, Some(code), "{src}");
    assert_eq!(diagnostic.primary_span.text(src), target, "{src}");
    diagnostic.message
}

#[test]
fn mismatches_identify_expected_and_actual_types() {
    for src in [
        "module m\nfn f(): i32 => true",
        "module m\nfn f() { let x: i32 = true }",
        "module m\nfn f(): i32 => if false { 1 } else { true }",
        "module m\nfn f(x: i32) {}\nfn g() { f(true) }",
    ] {
        assert_eq!(reject(src, "E0210", "true"), "expected `i32`, found `bool`");
    }
    assert_eq!(
        reject("module m\nfn f() { 1 }", "E0210", "1"),
        "expected `Unit`, found integer"
    );
    assert_eq!(
        reject("module m\nfn f(): i32 {}", "E0210", "{}"),
        "expected `i32`, found `Unit`"
    );
}

#[test]
fn inferred_locals_report_the_return_mismatch_at_the_use() {
    for (ret, init, message) in [
        ("i32", "true", "expected `i32`, found `bool`"),
        ("bool", "32", "expected `bool`, found integer"),
    ] {
        let src = format!("module m\nfn main(): {ret} {{ let x = {init}\nx }}");
        assert_eq!(reject(&src, "E0210", "x"), message);
    }
}

#[test]
fn integer_constraints_preserve_operand_order() {
    for (expr, target, message) in [
        ("1 + true", "true", "expected integer, found `bool`"),
        ("true + 1", "1", "expected `bool`, found integer"),
        ("!1", "1", "expected `bool`, found integer"),
    ] {
        let src = format!("module m\nfn f() {{ {expr}\n{{}} }}");
        assert_eq!(reject(&src, "E0210", target), message);
    }
}

#[test]
fn invalid_operators_report_the_symbol_and_operand_type() {
    for (expr, code, op, ty) in [
        ("true + false", "E0209", "+", "bool"),
        ("false < true", "E0209", "<", "bool"),
        ("-true", "E0211", "-", "bool"),
    ] {
        let msg = reject(&format!("module m\nfn f() {{ {expr}\n{{}} }}"), code, expr);
        assert!(msg.contains(op) && msg.contains(ty), "{msg}");
    }
}

#[test]
fn conditional_values_require_else_even_under_enclosing_expressions() {
    for body in [
        "if true { 1 }",
        "1 + if true { 1 }",
        "if false { 2 } else if true { 1 }",
    ] {
        reject(
            &format!("module m\nfn f(): i32 => {body}"),
            "E0212",
            "if true { 1 }",
        );
    }
    reject("module m\nfn f() { if 1 {} }", "E0210", "1");
}

#[test]
fn discarded_branches_may_differ_but_must_each_be_well_typed() {
    check(
        "module m\nfn f(): i32 { if true { 1 } else { false }\n3 }",
        |module| {
            let func = &module.functions[0];
            for (id, node) in module.ast.tree.iter() {
                if matches!(node.expr, Expr::If { .. }) {
                    assert_eq!(*module.types.get(func.expr_types[&id]), TypeKind::Unit);
                }
            }
        },
    );
    reject(
        "module m\nfn f() { if false { 1 + true }\nlet x: i32 = 1 }",
        "E0210",
        "true",
    );
}

#[test]
fn integer_context_reaches_blocks_branches_calls_and_arithmetic() {
    let src = "module m
        fn f(flag: bool): i64 {
            let x: i64 = { if flag { -42 } else { 1 + 2 } }
            twice(3) + x
        }
        fn twice(n: i64): i64 => 2 * n";
    check(src, |module| {
        for (id, node) in module.ast.tree.iter() {
            if matches!(node.expr, Expr::Literal(Literal::Int(_))) {
                let mut types = module
                    .functions
                    .iter()
                    .filter_map(|f| f.expr_types.get(&id));
                let ty = *types.next().unwrap();
                assert_eq!(*module.types.get(ty), TypeKind::Int(IntType::I64));
                assert!(types.next().is_none());
            }
        }
    });
}

#[test]
fn comparison_operands_use_integer_context_in_either_order() {
    for expr in ["n < 42", "42 < n", "2 + 3 == n", "n + 1 == 4"] {
        check(
            &format!("module m\nfn f(n: u8): bool => {expr}"),
            |module| {
                let func = &module.functions[0];
                for (id, node) in module.ast.tree.iter() {
                    let ty = module.types.get(func.expr_types[&id]);
                    let expected = if id == module.ast.functions[0].body {
                        TypeKind::Bool
                    } else {
                        TypeKind::Int(IntType::U8)
                    };
                    assert_eq!(*ty, expected, "{node:?}");
                }
            },
        );
    }
}

#[test]
fn comparison_infers_integer_type_through_groups_in_either_order() {
    for expr in ["((n)) == 1", "1 == ((n))"] {
        check(&format!("module m\nfn f(n: u8): bool => {expr}"), |_| {});
    }
}

#[test]
fn comparison_infers_integer_type_from_block_locals_in_either_order() {
    let block = "{ let n: u8 = 1\n n }";
    for expr in [format!("{block} == 1"), format!("1 == {block}")] {
        check(&format!("module m\nfn f(): bool => {expr}"), |module| {
            let func = &module.functions[0];
            let root = module.ast.functions[0].body;
            assert_eq!(*module.types.get(func.expr_types[&root]), TypeKind::Bool);
            for (id, node) in module.ast.tree.iter() {
                if matches!(node.expr, Expr::Literal(Literal::Int(_))) {
                    assert_eq!(
                        *module.types.get(func.expr_types[&id]),
                        TypeKind::Int(IntType::U8)
                    );
                }
            }
        });
    }
    for expr in [format!("{block} == 256"), format!("256 == {block}")] {
        let src = format!("module m\nfn f(): bool => {expr}");
        assert!(reject(&src, "E0213", "256").contains("u8"));
    }
}

#[test]
fn later_argument_constrains_aliases_without_changing_unrelated_locals() {
    let src = "module m
        fn f(): bool {
            let unused = 1
            let x = 2
            let y = x + 1
            let flag = accept(y)
            flag
        }
        fn accept(n: u8): bool => n == 3";
    check(src, |module| {
        let locals = &module.functions[0].locals;
        let kinds: Vec<_> = locals
            .iter()
            .map(|local| {
                assert!(local.type_span.is_none());
                *module.types.get(local.type_id)
            })
            .collect();
        assert_eq!(
            kinds,
            [
                TypeKind::Int(IntType::I32),
                TypeKind::Int(IntType::U8),
                TypeKind::Int(IntType::U8),
                TypeKind::Bool
            ]
        );
    });
}

#[test]
fn grouped_calls_report_errors_on_the_name_or_argument() {
    reject("module m\nfn f() => (((missing)))()", "E0205", "missing");
    let src = "module m\nfn take(x: bool) {}\nfn f() => ((take))(((42)))";
    assert_eq!(reject(src, "E0210", "42"), "expected `bool`, found integer");
}

#[test]
fn later_uses_check_grouped_literals_at_the_inferred_signed_boundary() {
    for value in ["-(((128)))", "(((127)))"] {
        check(
            &format!("module m\nfn f(): i8 {{ let x = {value}\nlet y = x\ny }}"),
            |_| {},
        );
    }
    for (value, target) in [("-(((129)))", "-(((129)))"), ("(((128)))", "128")] {
        let src = format!("module m\nfn f(): i8 {{ let x = {value}\nlet y = x\ny }}");
        assert_eq!(
            reject(&src, "E0213", target),
            "integer literal is out of range for `i8`"
        );
    }
}

#[test]
fn conflicting_uses_report_the_second_use_and_keep_the_first_type() {
    let src = "module m\nfn f(): i64 { let x = 42\nlet y: u8 = x\n(x) }";
    assert_eq!(reject(src, "E0210", "x"), "expected `i64`, found `u8`");
}

#[test]
fn integer_and_empty_block_are_incompatible_in_both_orders() {
    for (expr, target, message) in [
        ("1 == {}", "{}", "expected integer, found `Unit`"),
        ("{} == 1", "1", "expected `Unit`, found integer"),
    ] {
        assert_eq!(
            reject(
                &format!("module m\nfn f(): bool => {expr}"),
                "E0210",
                target
            ),
            message
        );
    }
}

#[test]
fn integer_ranges_include_signed_minima_and_unsigned_maxima() {
    for (name, bits) in [
        ("8", 8),
        ("16", 16),
        ("32", 32),
        ("64", 64),
        ("128", 128),
        ("size", usize::BITS),
    ] {
        let limit = 1u128 << (bits - 1);
        let max = u128::MAX >> (128 - bits);
        let src = format!(
            "module m\nfn lo(): i{name} => -{limit}\nfn hi(): i{name} => {}\nfn unsigned(): u{name} => {max}",
            limit - 1
        );
        check(&src, |_| {});
        for value in [limit.to_string(), format!("-{}", limit + 1)] {
            let msg = reject(
                &format!("module m\nfn f(): i{name} => {value}"),
                "E0213",
                &value,
            );
            assert!(msg.contains(&format!("i{name}")));
        }
        if let Some(next) = max.checked_add(1) {
            reject(
                &format!("module m\nfn f(): u{name} => {next}"),
                "E0213",
                &next.to_string(),
            );
        }
        reject(&format!("module m\nfn f(): u{name} => -1"), "E0211", "-1");
    }
}

#[test]
fn unconstrained_integers_default_to_i32_and_float_context_does_not_coerce() {
    reject("module m\nfn f() { 2147483648\n{} }", "E0213", "2147483648");
    assert_eq!(
        reject("module m\nfn f(): f32 => 1", "E0210", "1"),
        "expected `f32`, found integer"
    );
}
