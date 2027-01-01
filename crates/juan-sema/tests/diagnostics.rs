use juan_diagnostics::error::SpannedError;
use juan_lexer::Lexer;
use juan_parser::Parser;
use juan_sema::{analyzer::Analyzer, error::SemaError};
use juan_span::Interner;

#[track_caller]
fn analyze_error(src: &str) -> SpannedError<SemaError> {
    let mut lexer = Lexer::new(src);
    let mut interner = Interner::new();
    let parsed = Parser::new(&mut lexer, &mut interner)
        .unwrap()
        .parse()
        .unwrap();
    Analyzer::new(&parsed, &mut interner)
        .analyze()
        .err()
        .expect("expected semantic analysis to fail")
}

#[track_caller]
fn check_error(src: &str, code: &str, target: &str) {
    let err = analyze_error(src);
    let offset = src.rfind(target).unwrap();
    assert_eq!(err.span.range(), offset..offset + target.len(), "{src}");
    let diagnostic = err.into_diagnostic();
    assert_eq!(diagnostic.code, Some(code), "{src}");
    assert_eq!(diagnostic.primary_span.text(src), target);
    assert!(
        diagnostic
            .labels
            .iter()
            .any(|label| label.span == diagnostic.primary_span)
    );
}

#[test]
fn duplicates_highlight_the_second_declaration() {
    for (src, code) in [
        ("module m\nfn f(dup: i32, dup: bool) {}", "E0201"),
        ("module m\nfn dup() {}\nfn dup() {}", "E0202"),
        (
            "module m\nfn f() { let dup: i32 = 1\nlet dup: i32 = 2 }",
            "E0203",
        ),
    ] {
        check_error(src, code, "dup");
    }
}

#[test]
fn unresolved_names_distinguish_local_reads_from_calls() {
    check_error("module m\nfn f() => missing", "E0204", "missing");
    check_error("module m\nfn f() => missing(1)", "E0205", "missing");
}

#[test]
fn reads_cannot_see_current_or_later_declarations() {
    for src in [
        "module m\nfn f() { let x: i32 = x }",
        "module m\nfn f() { x\nlet x: i32 = 1 }",
    ] {
        let err = analyze_error(src);
        assert!(matches!(err.kind, SemaError::UndefinedVariable(ref name) if name == "x"));
        let read = if src.contains("= x") {
            src.rfind('x')
        } else {
            src.find('x')
        };
        assert_eq!(err.span.start(), read.unwrap(), "{src}");
    }
}

#[test]
fn locals_do_not_escape_blocks_branches_or_functions() {
    for src in [
        "module m\nfn f() { { let hidden: i32 = 1 }\nhidden }",
        "module m\nfn f() { if true { let hidden: i32 = 1 } else { hidden } }",
        "module m\nfn f(hidden: i32) {}\nfn g() => hidden",
    ] {
        check_error(src, "E0204", "hidden");
    }
}

#[test]
fn analysis_visits_unused_bodies_and_unexecuted_expressions() {
    for src in [
        "module m\nfn main() {}\nfn unused() => missing",
        "module m\nfn f() { if false { missing } }",
        "module m\nfn f() { if true {} else { missing } }",
        "module m\nfn f() { missing\n42 }",
        "module m\nfn f() { let unused: i32 = -missing }",
        "module m\nfn f(x: i32): i32 => x\nfn g() => f(f(missing))",
    ] {
        check_error(src, "E0204", "missing");
    }
}

#[test]
fn forward_calls_check_too_many_and_too_few_arguments() {
    for (args, count) in [("", 0), ("1, 2", 2)] {
        let src = format!("module m\nfn f() => later({args})\nfn later(x: i32) {{}}");
        let err = analyze_error(&src);
        assert_eq!(err.span.start(), src.find("later").unwrap());
        assert!(matches!(err.kind, SemaError::ArgumentCountMismatch {
            name, expected: 1, actual
        } if name == "later" && actual == count));
    }
}

#[test]
fn invalid_call_targets_highlight_only_the_callee() {
    for target in ["42", "true", "{ 1 }", "f()"] {
        let src = format!("module m\nfn f() => {target}(2)");
        check_error(&src, "E0206", target);
    }
}

#[test]
fn arity_error_highlights_the_call_and_reports_both_counts() {
    let src = "module m\nfn add(a: i32, b: i32): i32 => a+b\nfn f() => add(5)";
    let err = analyze_error(src);
    assert!(matches!(&err.kind, SemaError::ArgumentCountMismatch {
        name, expected: 2, actual: 1
    } if name == "add"));
    let diagnostic = err.into_diagnostic();
    assert_eq!(diagnostic.code, Some("E0207"));
    assert_eq!(diagnostic.primary_span.start(), src.rfind("add").unwrap());
    assert_eq!(diagnostic.primary_span.text(src), "add");
    assert!(
        diagnostic
            .labels
            .iter()
            .any(|label| label.span == diagnostic.primary_span)
    );
}

#[test]
fn unknown_types_highlight_the_type_in_either_signature_position() {
    for src in [
        "module m\nfn f(x: Missing) {}",
        "module m\nfn f(): Missing => 0",
    ] {
        check_error(src, "E0208", "Missing");
    }
}
