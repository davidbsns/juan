use juan_ast::{Expr, Literal};
use juan_lexer::Lexer;
use juan_parser::Parser;
use juan_sema::{SemanticModule, analyzer::Analyzer};
use juan_types::{IntType, TypeKind};

#[track_caller]
fn check(src: &str, verify: impl FnOnce(&SemanticModule<'_>)) {
    let mut lexer = Lexer::new(src);
    let ast = Parser::new(&mut lexer).unwrap().parse().unwrap();
    let module = Analyzer::new(&ast, src)
        .analyze()
        .unwrap_or_else(|err| panic!("{src}: {err}"));
    verify(&module);
}

#[track_caller]
fn reject(src: &str, code: &str, target: &str) -> String {
    let mut lexer = Lexer::new(src);
    let ast = Parser::new(&mut lexer).unwrap().parse().unwrap();
    let err = Analyzer::new(&ast, src)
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
        "module m\nfn f(): i32 => 1 + true",
        "module m\nfn f(): i32 => if false { 1 } else { true }",
        "module m\nfn f(x: i32) {}\nfn g() { f(true) }",
    ] {
        assert_eq!(reject(src, "E0210", "true"), "expected `i32`, found `bool`");
    }
    assert_eq!(
        reject("module m\nfn f() { 1 }", "E0210", "1"),
        "expected `Unit`, found `i32`"
    );
    assert_eq!(
        reject("module m\nfn f(): i32 {}", "E0210", "{}"),
        "expected `i32`, found `Unit`"
    );
}

#[test]
fn invalid_operators_report_the_symbol_and_operand_type() {
    for (expr, code, op, ty) in [
        ("true + false", "E0209", "+", "bool"),
        ("false < true", "E0209", "<", "bool"),
        ("-true", "E0211", "-", "bool"),
        ("!1", "E0211", "!", "i32"),
    ] {
        let msg = reject(&format!("module m\nfn f() {{ {expr}\n0 }}"), code, expr);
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
        "expected `f32`, found `i32`"
    );
}
