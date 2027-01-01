use juan_ast::{Expr, ParsedModule, Stmt};
use juan_lexer::Lexer;
use juan_parser::Parser;
use juan_sema::{Binding, SemanticModule, analyzer::Analyzer};
use juan_span::Interner;
use juan_types::{FunctionId, IntType, LocalId, TypeKind};

#[track_caller]
fn parse(src: &str) -> (ParsedModule, Interner) {
    let mut lexer = Lexer::new(src);
    let mut interner = Interner::new();
    let parsed = Parser::new(&mut lexer, &mut interner)
        .unwrap()
        .parse()
        .unwrap();
    (parsed, interner)
}

#[test]
fn empty_module_has_no_functions_or_ids() {
    let src = "module empty";
    let (ast, mut interner) = parse(src);
    let module = Analyzer::new(&ast, &mut interner).analyze().unwrap();
    assert!(module.functions.is_empty());
    assert!(module.lookup.is_empty());
}

#[test]
fn signatures_and_ids_follow_declaration_order() {
    let src = "module m
        fn z(flag: bool, x: i32): i32 => x
        fn a() {}
        fn ready(): bool => true";
    let (ast, mut interner) = parse(src);
    let module = Analyzer::new(&ast, &mut interner).analyze().unwrap();
    let expected = [
        (
            "z",
            &[TypeKind::Bool, TypeKind::Int(IntType::I32)][..],
            TypeKind::Int(IntType::I32),
        ),
        ("a", &[], TypeKind::Unit),
        ("ready", &[], TypeKind::Bool),
    ];
    assert_eq!(module.lookup.len(), expected.len());
    assert_eq!(module.functions.len(), expected.len());
    for (i, (name, params, result)) in expected.into_iter().enumerate() {
        assert_eq!(
            module.lookup[&interner.get(name).unwrap()],
            FunctionId::new(i)
        );
        let signature = &module.functions[i].signature;
        assert!(
            signature
                .parameter_types
                .iter()
                .map(|id| module.types.get(*id))
                .eq(params)
        );
        assert_eq!(*module.types.get(signature.return_type), result);
    }
}

#[test]
fn declarations_include_unused_parameters_and_locals() {
    let src = "module m
        fn f(first: i32, second: bool) {
            let unused: i32 = 1
            let flag: bool = false
        }";
    let (ast, mut interner) = parse(src);
    let module = Analyzer::new(&ast, &mut interner).analyze().unwrap();
    let decl = &ast.functions[0];
    let func = &module.functions[0];
    let Expr::Block { statements, .. } = &ast.tree[decl.body].expr else {
        panic!("expected a block");
    };
    let names = decl
        .params
        .iter()
        .map(|p| p.name.span)
        .chain(statements.iter().map(|stmt| {
            let Stmt::VariableDecl { name, .. } = stmt else {
                panic!("expected a declaration");
            };
            name.span
        }));
    assert_eq!(func.locals.len(), 4);
    assert_eq!(func.declarations.len(), 4);
    assert!(func.bindings.is_empty());
    for (index, span) in names.enumerate() {
        assert_eq!(func.declarations[&span], LocalId::new(index));
        assert_eq!(func.locals[index].name, span);
    }
}

// Compare reads in source order, independent of hash map iteration and arena allocation.
#[track_caller]
fn check_reads(module: &SemanticModule<'_>, src: &str, index: usize, expected: &[(&str, u32)]) {
    let func = &module.functions[index];
    let mut reads = Vec::new();
    for (&id, binding) in &func.bindings {
        let node = &module.ast.tree[id];
        assert!(matches!(node.expr, Expr::Identifier(_)));
        let Binding::Local(local) = binding else {
            panic!("unexpected function binding at {:?}", node.span);
        };
        let declaration = func.locals[*local].name;
        assert_eq!(func.declarations[&declaration], *local);
        assert_eq!(declaration.text(src), node.span.text(src));
        reads.push((node.span.start(), (node.span.text(src), local.raw())));
    }
    reads.sort_by_key(|&(start, _)| start);
    let actual: Vec<_> = reads.into_iter().map(|(_, read)| read).collect();
    assert_eq!(actual, expected, "{src}");
}

#[test]
fn repeated_reads_share_a_local_and_ids_restart_per_function() {
    let src = "module m
        fn double(x: i32): i32 => x + x
        fn negate(y: i32): i32 => -y";
    let (ast, mut interner) = parse(src);
    let module = Analyzer::new(&ast, &mut interner).analyze().unwrap();
    check_reads(&module, src, 0, &[("x", 0), ("x", 0)]);
    check_reads(&module, src, 1, &[("y", 0)]);
}

#[test]
fn shadow_initializer_reads_outer_local_and_block_exit_restores_it() {
    let src = "module m
        fn f(x: i32): i32 {
            { let x: i32 = x + 1
              x }
            x
        }";
    let (ast, mut interner) = parse(src);
    let module = Analyzer::new(&ast, &mut interner).analyze().unwrap();
    check_reads(&module, src, 0, &[("x", 0), ("x", 1), ("x", 0)]);
}

#[test]
fn sibling_branches_allocate_distinct_locals() {
    let src = "module m
        fn f(flag: bool): i32 {
            if !flag { let x: i32 = 1
                       x } else { let x: i32 = 2
                                  x }
        }";
    let (ast, mut interner) = parse(src);
    let module = Analyzer::new(&ast, &mut interner).analyze().unwrap();
    check_reads(&module, src, 0, &[("flag", 0), ("x", 1), ("x", 2)]);
}

#[test]
fn nested_initializer_binds_each_read_to_its_own_declaration() {
    let src = "module m
        fn f(): i32 {
            let x: i32 = { let x: i32 = 4
                           x }
            x
        }";
    let (ast, mut interner) = parse(src);
    let module = Analyzer::new(&ast, &mut interner).analyze().unwrap();
    let func = &module.functions[0];
    let mut declarations: Vec<_> = func.declarations.iter().collect();
    declarations.sort_by_key(|(span, _)| span.start());
    assert_eq!(declarations.len(), 2);
    let outer = declarations[0].1;
    let inner = declarations[1].1;
    assert_ne!(outer, inner);
    check_reads(&module, src, 0, &[("x", inner.raw()), ("x", outer.raw())]);
}

#[test]
fn forward_mutual_and_recursive_calls_bind_the_callee_identifier() {
    let src = "module m
        fn first(): i32 => second()
        fn second(): i32 => first()
        fn third(): i32 => third()";
    let (ast, mut interner) = parse(src);
    let module = Analyzer::new(&ast, &mut interner).analyze().unwrap();
    for (i, target) in [1, 0, 2].into_iter().enumerate() {
        let body = ast.functions[i].body;
        let Expr::Call { callee, .. } = &ast.tree[body].expr else {
            panic!("expected a call");
        };
        let bindings = &module.functions[i].bindings;
        assert_eq!(bindings.len(), 1);
        assert!(matches!(bindings[callee], Binding::Function(id) if id == FunctionId::new(target)));
    }
}

#[test]
fn nested_calls_resolve_both_callees_and_all_arguments() {
    let src = "module m
        fn f(x: i32, y: i32): i32 => add(neg(y), x)
        fn neg(n: i32): i32 => -n
        fn add(a: i32, b: i32): i32 => a + b";
    let (ast, mut interner) = parse(src);
    let module = Analyzer::new(&ast, &mut interner).analyze().unwrap();
    let bindings = &module.functions[0].bindings;
    assert_eq!(bindings.len(), 4);
    for (&id, binding) in bindings {
        let node = &ast.tree[id];
        assert!(matches!(node.expr, Expr::Identifier(_)));
        match node.span.text(src) {
            "add" => assert!(matches!(binding, Binding::Function(id) if *id == FunctionId::new(2))),
            "neg" => assert!(matches!(binding, Binding::Function(id) if *id == FunctionId::new(1))),
            "x" => assert!(matches!(binding, Binding::Local(id) if *id == LocalId::new(0))),
            "y" => assert!(matches!(binding, Binding::Local(id) if *id == LocalId::new(1))),
            other => panic!("unexpected binding for {other}"),
        }
    }
}
