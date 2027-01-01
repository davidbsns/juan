use juan_ast::{BinaryOp, Expr, ExprId, Literal, ParsedModule, Stmt, SyntaxTree, UnaryOp};
use juan_diagnostics::error::SpannedError;
use juan_lexer::{Lexer, error::LexerError, tokens::TokenKind};
use juan_parser::{Parser, error::ParserError};
use juan_span::Interner;

fn parse(src: &str) -> Result<ParsedModule, SpannedError<ParserError>> {
    let mut lexer = Lexer::new(src);
    let mut interner = Interner::new();
    Parser::new(&mut lexer, &mut interner)?.parse()
}

#[track_caller]
fn body(src: &str) -> (SyntaxTree, ExprId) {
    let module = parse(src).unwrap_or_else(|err| panic!("{src}\n{err:?}"));
    assert_eq!(module.functions.len(), 1, "{src}");
    (module.tree, module.functions[0].body)
}

#[track_caller]
fn binary(tree: &SyntaxTree, id: ExprId, expected: BinaryOp) -> (ExprId, ExprId) {
    let Expr::BinaryOp { op, left, right } = tree[id].expr else {
        panic!("expected {expected:?}, got {:?}", tree[id]);
    };
    assert_eq!(op, expected);
    (left, right)
}

#[test]
fn module_path_excludes_leading_whitespace_and_trailing_newlines() {
    for src in ["module game.ui.menu", "\r\n  module game.ui.menu  \r\n\n"] {
        let module = parse(src).unwrap();
        assert_eq!(module.decl.path.span.text(src), "game.ui.menu");
        assert!(module.functions.is_empty());
        assert!(module.tree.is_empty());
    }
}

#[test]
fn declarations_keep_source_order_and_exact_signature_spans() {
    let src = "module m\nfn pick(\n x: i32,\n ok: bool,\n): i32 => x\n\nfn empty() {}\n";
    let module = parse(src).unwrap();
    let [pick, empty] = module.functions.as_slice() else {
        panic!("expected two functions")
    };
    assert_eq!(pick.name.span.text(src), "pick");
    assert_eq!(
        pick.span.text(src),
        "fn pick(\n x: i32,\n ok: bool,\n): i32 => x"
    );
    assert_eq!(
        pick.return_type.as_ref().unwrap().name.span.text(src),
        "i32"
    );
    assert_eq!(pick.params.len(), 2);
    for (param, (name, ty, text)) in pick
        .params
        .iter()
        .zip([("x", "i32", "x: i32"), ("ok", "bool", "ok: bool")])
    {
        assert_eq!(param.name.span.text(src), name);
        assert_eq!(param.ty.name.span.text(src), ty);
        assert_eq!(param.span.text(src), text);
    }
    assert_eq!(
        module.tree[pick.body].expr,
        Expr::Identifier(pick.params[0].name.symbol)
    );
    assert_eq!(empty.span.text(src), "fn empty() {}");
    assert!(empty.params.is_empty());
    assert!(empty.return_type.is_none());
    assert_eq!(module.tree[empty.body].span.text(src), "{}");
}

#[test]
fn literals_preserve_their_value_and_spelling() {
    for (text, value) in [
        ("true", Literal::Bool(true)),
        ("false", Literal::Bool(false)),
        ("0", Literal::Int(0)),
        ("007", Literal::Int(7)),
        ("9223372036854775807", Literal::Int(i64::MAX as u128)),
    ] {
        let src = format!("module m\nfn f() => {text}");
        let (tree, root) = body(&src);
        assert_eq!(tree[root].expr, Expr::Literal(value));
        assert_eq!(tree[root].span.text(&src), text);
    }
}

#[test]
fn comparisons_bind_more_loosely_than_arithmetic_on_both_sides() {
    for (symbol, op) in [
        ("==", BinaryOp::Eq),
        ("!=", BinaryOp::Ne),
        (">", BinaryOp::Gt),
        (">=", BinaryOp::Ge),
        ("<", BinaryOp::Lt),
        ("<=", BinaryOp::Le),
    ] {
        let expr = format!("a + b * c {symbol} d - e / f");
        let src = format!("module m\nfn f() => {expr}");
        let (tree, root) = body(&src);
        assert_eq!(tree[root].span.text(&src), expr);
        let (left, right) = binary(&tree, root, op);
        let (a, product) = binary(&tree, left, BinaryOp::Add);
        let (d, quotient) = binary(&tree, right, BinaryOp::Sub);
        let (b, c) = binary(&tree, product, BinaryOp::Mul);
        let (e, f) = binary(&tree, quotient, BinaryOp::Div);
        assert_eq!(
            [a, b, c, d, e, f].map(|id| tree[id].span.text(&src)),
            ["a", "b", "c", "d", "e", "f"]
        );
    }
}

#[test]
fn operators_of_equal_precedence_group_to_the_left() {
    for (expr, outer, inner) in [
        ("a-b-c", BinaryOp::Sub, BinaryOp::Sub),
        ("a/b%c", BinaryOp::Rem, BinaryOp::Div),
        ("a%b*c", BinaryOp::Mul, BinaryOp::Rem),
        ("a+b-c", BinaryOp::Sub, BinaryOp::Add),
    ] {
        let src = format!("module m\nfn f() => {expr}");
        let (tree, root) = body(&src);
        let (left, c) = binary(&tree, root, outer);
        let (a, b) = binary(&tree, left, inner);
        assert_eq!(
            [a, b, c].map(|id| tree[id].span.text(&src)),
            ["a", "b", "c"]
        );
    }
}

#[test]
fn grouping_can_override_associativity_and_nest_comparisons() {
    for (expr, outer, grouped, inner_op) in [
        ("a-(b-c)", BinaryOp::Sub, "(b-c)", BinaryOp::Sub),
        ("a == (b < c)", BinaryOp::Eq, "(b < c)", BinaryOp::Lt),
    ] {
        let src = format!("module m\nfn f() => {expr}");
        let (tree, root) = body(&src);
        let (_, right) = binary(&tree, root, outer);
        let Expr::Group { inner } = tree[right].expr else {
            panic!("expected a group, got {:?}", tree[right]);
        };
        assert_eq!(tree[root].span.text(&src), expr);
        assert_eq!(tree[right].span.text(&src), grouped);
        assert_eq!(tree[inner].span.text(&src), &grouped[1..grouped.len() - 1]);
        binary(&tree, inner, inner_op);
    }
}

#[test]
fn binary_span_includes_both_grouped_operands() {
    let expr = "(1 + 2) * (3 + 4)";
    let src = format!("module m\nfn f() => {expr}");
    let (tree, root) = body(&src);
    let (left, right) = binary(&tree, root, BinaryOp::Mul);
    assert_eq!(tree[root].span.text(&src), expr);
    for (id, text) in [(left, "(1 + 2)"), (right, "(3 + 4)")] {
        assert_eq!(tree[id].span.text(&src), text);
        let Expr::Group { inner } = tree[id].expr else {
            panic!("expected a group, got {:?}", tree[id]);
        };
        binary(&tree, inner, BinaryOp::Add);
    }
}

#[test]
fn empty_multiline_parameter_and_argument_lists_keep_their_closing_parens() {
    let src = "module m\nfn f(\n): i32 =>\n g(\n)";
    let (tree, root) = body(src);
    let Expr::Call { args, .. } = &tree[root].expr else {
        panic!("expected a call");
    };
    assert!(args.is_empty());
    assert_eq!(tree[root].span.text(src), "g(\n)");
}

#[test]
fn missing_initializer_after_blank_lines_points_to_the_closing_brace() {
    let src = "module m\nfn f() { let x: i32 =\n\n}";
    let err = error_at(src, src.find('}').unwrap(), "}");
    assert!(matches!(err.kind, ParserError::MissingInitializer));
}

#[test]
fn postfix_calls_bind_before_prefix_operators() {
    let src = "module m\nfn f() => !-get() * 2";
    let (tree, root) = body(src);
    let (left, _) = binary(&tree, root, BinaryOp::Mul);
    let Expr::UnaryOp {
        op: UnaryOp::Not,
        operand,
    } = tree[left].expr
    else {
        panic!("expected !")
    };
    let Expr::UnaryOp {
        op: UnaryOp::Neg,
        operand: call,
    } = tree[operand].expr
    else {
        panic!("expected -")
    };
    let Expr::Call { callee, ref args } = tree[call].expr else {
        panic!("expected call")
    };
    assert!(args.is_empty());
    assert_eq!(
        [left, operand, call, callee].map(|id| tree[id].span.text(src)),
        ["!-get()", "-get()", "get()", "get"]
    );
}

#[test]
fn nested_calls_keep_argument_order_and_trailing_comma() {
    let src = "module m\nfn f() => outer(\n inner(1, 2),\n a < b,\n false,\n)";
    let (tree, root) = body(src);
    let Expr::Call { callee, ref args } = tree[root].expr else {
        panic!("expected call")
    };
    assert_eq!(tree[callee].span.text(src), "outer");
    let [inner, comparison, flag] = args.as_slice() else {
        panic!("expected three arguments")
    };
    assert_eq!(tree[*inner].span.text(src), "inner(1, 2)");
    binary(&tree, *comparison, BinaryOp::Lt);
    assert_eq!(tree[*flag].expr, Expr::Literal(Literal::Bool(false)));
}

#[test]
fn block_keeps_declarations_and_discarded_expressions_separate_from_tail() {
    let src = "module m\nfn f() {\n let x: i32 = 1 + 2\n x\n x * 3\n\n}";
    let (tree, root) = body(src);
    let Expr::Block {
        ref statements,
        tail: Some(tail),
    } = tree[root].expr
    else {
        panic!("expected block with tail")
    };
    let [
        Stmt::VariableDecl {
            name,
            span,
            var_type,
            value,
        },
        Stmt::ExprStmt(discarded),
    ] = statements.as_slice()
    else {
        panic!("unexpected statements: {statements:?}")
    };
    assert_eq!(span.text(src), "let x: i32 = 1 + 2");
    assert_eq!(name.span.text(src), "x");
    assert_eq!(var_type.as_ref().unwrap().name.span.text(src), "i32");
    binary(&tree, *value, BinaryOp::Add);
    assert_eq!(tree[*discarded].span.text(src), "x");
    binary(&tree, tail, BinaryOp::Mul);
}

#[test]
fn ungroup_preserves_the_original_callee_and_identifier_spans() {
    let src = "module m\nfn f() => (((identity)))(42)";
    let (tree, root) = body(src);
    let Expr::Call { callee, .. } = tree[root].expr else {
        panic!("expected call");
    };
    let inner = tree.ungroup(callee);
    assert_eq!(tree.ungroup(inner), inner);
    assert!(matches!(tree[inner].expr, Expr::Identifier(_)));
    assert_eq!(tree[inner].span.text(src), "identity");
    assert_eq!(tree[callee].span.text(src), "(((identity)))");
    assert_eq!(tree[root].span.text(src), "(((identity)))(42)");
}

#[test]
fn inferred_declaration_preserves_multiline_initializer_without_a_type_span() {
    let src = "module m\nfn f() { let x =\n (1 + 2)\nx }";
    let (tree, root) = body(src);
    let Expr::Block { statements, .. } = &tree[root].expr else {
        panic!("expected block");
    };
    let [
        Stmt::VariableDecl {
            name,
            span,
            var_type: None,
            value,
        },
    ] = statements.as_slice()
    else {
        panic!("expected one unannotated declaration");
    };
    assert_eq!(name.span.text(src), "x");
    assert_eq!(span.text(src), "let x =\n (1 + 2)");
    assert_eq!(tree[*value].span.text(src), "(1 + 2)");
}

#[test]
fn empty_blocks_and_trailing_declarations_have_no_tail() {
    for (content, count) in [
        ("", 0),
        ("\n\n", 0),
        ("let x: i32 = 1", 1),
        ("42\nlet x: i32 = 1", 2),
    ] {
        let (tree, root) = body(&format!("module m\nfn f() {{ {content} }}"));
        let Expr::Block {
            ref statements,
            tail,
        } = tree[root].expr
        else {
            panic!("expected block")
        };
        assert_eq!(statements.len(), count);
        assert_eq!(tail, None);
    }
}

#[test]
fn newlines_resume_separating_statements_after_nested_parentheses() {
    let src = "module m\nfn f() { g((1\n+ 2)\n* 3)\n-4 }";
    let (tree, root) = body(src);
    let Expr::Block {
        ref statements,
        tail: Some(tail),
    } = tree[root].expr
    else {
        panic!("expected block")
    };
    let [Stmt::ExprStmt(call)] = statements.as_slice() else {
        panic!("expected one discarded call")
    };
    assert_eq!(tree[*call].span.text(src), "g((1\n+ 2)\n* 3)");
    assert_eq!(tree[tail].span.text(src), "-4");
}

#[test]
fn else_if_is_a_nested_conditional_with_its_own_span() {
    let src = "module m\nfn f() => if a { 1 } else if b { 2 } else { 3 }\n";
    let (tree, root) = body(src);
    let Expr::If {
        condition,
        then_branch,
        else_branch: Some(nested),
    } = tree[root].expr
    else {
        panic!("expected outer if")
    };
    assert_eq!(tree[condition].span.text(src), "a");
    assert_eq!(tree[then_branch].span.text(src), "{ 1 }");
    assert_eq!(tree[nested].span.text(src), "if b { 2 } else { 3 }");
    let Expr::If {
        else_branch: Some(last),
        ..
    } = tree[nested].expr
    else {
        panic!("expected else if")
    };
    assert_eq!(tree[last].span.text(src), "{ 3 }");
    assert_eq!(tree[root].span.end(), tree[last].span.end());
}

#[test]
fn if_without_else_stops_before_the_next_statement() {
    let src = "module m\nfn f() { if true {}\n42 }";
    let (tree, root) = body(src);
    let Expr::Block {
        ref statements,
        tail: Some(tail),
    } = tree[root].expr
    else {
        panic!("expected block")
    };
    let [Stmt::ExprStmt(id)] = statements.as_slice() else {
        panic!("expected one statement")
    };
    assert!(matches!(
        tree[*id].expr,
        Expr::If {
            else_branch: None,
            ..
        }
    ));
    assert_eq!(tree[*id].span.text(src), "if true {}");
    assert_eq!(tree[tail].span.text(src), "42");
}

#[track_caller]
fn error_at(src: &str, offset: usize, text: &str) -> SpannedError<ParserError> {
    let err = parse(src).unwrap_err();
    assert_eq!(err.span.range(), offset..offset + text.len(), "{src:?}");
    assert_eq!(err.span.text(src), text);
    err
}

#[test]
fn missing_module_or_path_component_reports_the_exact_token() {
    use TokenKind::*;
    for (src, text, expected, found) in [
        ("", "", Module, Eof),
        ("\r\nfn f() {}", "fn", Module, Fn),
        ("module ", "", Identifier, Eof),
        ("module a.", "", Identifier, Eof),
        ("module a..b", ".", Identifier, Dot),
        ("module a.true", "true", Identifier, True),
    ] {
        let offset = src.rfind(text).unwrap();
        let err = error_at(src, offset, text);
        assert!(
            matches!(err.kind, ParserError::ExpectedToken { expected: e, found: f }
            if (e, f) == (expected, found)),
            "{src:?}: {err:?}"
        );
    }
}

#[test]
fn module_must_end_before_first_declaration() {
    let src = "module test fn f() {}";
    let err = error_at(src, src.find("fn").unwrap(), "fn");
    assert!(
        matches!(err.kind, ParserError::ExpectedOneOf {found:TokenKind::Fn, ref expected}
        if expected.contains(&TokenKind::Newline) && expected.contains(&TokenKind::Eof))
    );
    assert_eq!(err.into_diagnostic().code, Some("E0103"));
}

#[test]
fn missing_commas_in_parameters_and_arguments_point_to_next_item() {
    for src in [
        "module m\nfn f(x: i32 y: bool) {}",
        "module m\nfn f() => g(x y)",
    ] {
        let err = error_at(src, src.find('y').unwrap(), "y");
        assert!(matches!(
            err.kind,
            ParserError::ExpectedToken {
                expected: TokenKind::Comma,
                found: TokenKind::Identifier
            }
        ));
    }
}

#[test]
fn missing_expression_reports_eof_or_unexpected_separator() {
    for (expr, text, found) in [
        ("", "", TokenKind::Eof),
        ("-", "", TokenKind::Eof),
        ("a +", "", TokenKind::Eof),
        ("a ==", "", TokenKind::Eof),
        ("()", ")", TokenKind::RParen),
        ("g(1,,2)", ",", TokenKind::Comma),
    ] {
        let src = format!("module m\nfn f() => {expr}");
        let err = error_at(&src, src.rfind(text).unwrap(), text);
        assert!(
            matches!(err.kind,ParserError::ExpectedExpression{found: actual} if actual == found)
        );
    }
}

#[test]
fn oversized_integer_points_at_the_entire_literal() {
    let digits = "340282366920938463463374607431768211456";
    let src = format!("module m\nfn f() => {digits} + 1");
    let err = error_at(&src, src.find(digits).unwrap(), digits);
    assert!(matches!(err.kind, ParserError::IntegerLiteralOverflow));
    let d = err.into_diagnostic();
    assert_eq!(d.code, Some("E0105"));
    assert!(d.help.is_some());
}

#[test]
fn mismatched_delimiters_label_both_the_opening_and_closing_locations() {
    for (src, open, found, expected) in [
        ("module m\nfn f() { g((1 }", '(', "}", TokenKind::RParen),
        ("module m\nfn f() { { 1 )", '{', ")", TokenKind::RBrace),
        ("module m\nfn f(x: i32,\n", '(', "", TokenKind::RParen),
    ] {
        let err = error_at(src, src.rfind(found).unwrap(), found);
        let ParserError::UnclosedDelimiter {
            opening,
            expected: kind,
        } = err.kind
        else {
            panic!("{err:?}")
        };
        assert_eq!(kind, expected);
        assert_eq!(opening.start(), src.rfind(open).unwrap());
        let primary = err.span;
        let d = err.into_diagnostic();
        assert_eq!(d.code, Some("E0109"));
        assert_eq!(d.primary_span, primary);
        assert_eq!(d.labels.len(), 2);
        assert_eq!(d.labels[0].span, opening);
        assert_eq!(d.labels[1].span, primary);
    }
}

#[test]
fn chained_comparison_labels_skip_the_entire_middle_operand() {
    let src = "module m\nfn f() => a <= g(b + 1) * 2 != c";
    let err = error_at(src, src.find("!=").unwrap(), "!=");
    assert!(matches!(err.kind, ParserError::ChainedComparison { .. }));
    let d = err.into_diagnostic();
    assert_eq!(d.code, Some("E0110"));
    assert_eq!(d.labels.len(), 2);
    assert_eq!(d.labels[0].span.text(src), "<=");
    assert_eq!(d.labels[1].span.text(src), "!=");
}

#[test]
fn first_and_later_lexer_errors_retain_their_utf8_span_and_code() {
    for src in ["\u{1f980}module m", "module m\r\nfn f() => 1 + \u{1f980}"] {
        let err = error_at(src, src.find('\u{1f980}').unwrap(), "\u{1f980}");
        assert!(matches!(
            err.kind,
            ParserError::Lexer(LexerError::InvalidCharacter)
        ));
        let span = err.span;
        let d = err.into_diagnostic();
        assert_eq!(d.code, Some("E0001"));
        assert_eq!(d.primary_span, span);
        assert_eq!(d.labels[0].span, span);
    }
}

#[test]
fn unterminated_string_keeps_the_opening_quote_as_its_label() {
    let src = "module m\nfn f() => \"oops";
    let err = error_at(src, src.find('"').unwrap(), "\"");
    assert!(matches!(
        err.kind,
        ParserError::Lexer(LexerError::UnterminatedString)
    ));
    let d = err.into_diagnostic();
    assert_eq!(d.code, Some("E0002"));
    assert_eq!(d.labels[0].span.text(src), "\"");
}
