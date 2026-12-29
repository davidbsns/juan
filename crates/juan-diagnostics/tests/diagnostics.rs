use std::{env, process::Command};

use juan_diagnostics::{
    error::SpannedError,
    render::{Diagnostic, IntoDiagnostic, Severity, render},
};
use juan_span::Span;

#[derive(Debug, thiserror::Error)]
#[error("unexpected {0}")]
struct Unexpected(&'static str);

impl IntoDiagnostic for Unexpected {
    fn into_diagnostic(self, span: Span) -> Diagnostic {
        Diagnostic::error(span, self.to_string())
            .code("E1234")
            .label(span, "unexpected token")
    }
}

#[test]
fn spanned_error_displays_the_underlying_message() {
    let error = SpannedError {
        kind: Unexpected("token"),
        span: Span::new(2, 7),
    };
    assert_eq!(error.to_string(), "unexpected token");
}

#[test]
fn mapping_changes_kind_and_preserves_location() {
    for span in [Span::new(0, 0), Span::new(3, 7), Span::new(99, 99)] {
        let error = SpannedError {
            kind: "token",
            span,
        };
        let mapped = error.map(Unexpected).map(|kind| kind.to_string());
        assert_eq!(mapped.span, span);
        assert_eq!(mapped.kind, "unexpected token");
    }
}

#[test]
fn mapped_error_forwards_its_span_to_the_diagnostic() {
    let span = Span::new(4, 6);
    let diagnostic = SpannedError { kind: "==", span }
        .map(Unexpected)
        .into_diagnostic();
    assert_eq!(diagnostic.primary_span, span);
    assert_eq!(diagnostic.message, "unexpected ==");
    assert_eq!(diagnostic.code, Some("E1234"));
    assert_eq!(diagnostic.labels.len(), 1);
    assert_eq!(diagnostic.labels[0].span, span);
    assert_eq!(diagnostic.labels[0].message, "unexpected token");
}

#[test]
fn new_error_has_no_optional_annotations() {
    let span = Span::new(8, 8);
    let d = Diagnostic::error(span, "missing expression".into());
    assert!(matches!(d.severity, Severity::Error));
    assert_eq!(d.message, "missing expression");
    assert_eq!(d.primary_span, span);
    assert_eq!(d.code, None);
    assert_eq!(d.help, None);
    assert!(d.labels.is_empty());
    assert!(d.notes.is_empty());
}

#[test]
fn labels_preserve_order_and_do_not_move_the_primary_span() {
    let first = Span::new(0, 1);
    let second = Span::new(4, 5);
    let d = Diagnostic::error(second, "duplicate".into())
        .label(first, "first binding")
        .label(second, "duplicate binding");
    assert_eq!(d.primary_span, second);
    let labels: Vec<_> = d
        .labels
        .iter()
        .map(|l| (l.span, l.message.as_str()))
        .collect();
    assert_eq!(
        labels,
        [(first, "first binding"), (second, "duplicate binding")]
    );
}

#[test]
fn notes_accumulate_independently_of_help_and_code() {
    let d = Diagnostic::error(Span::new(0, 1), "invalid token".into())
        .note("first note")
        .code("E1234")
        .help("try another token")
        .note("second note");
    assert_eq!(d.notes, ["first note", "second note"]);
    assert_eq!(d.help, Some("try another token"));
    assert_eq!(d.code, Some("E1234"));
}

// render() prints directly to stdout. Run just this test in a child process
// to inspect its output without redirecting other tests or changing the API.
#[test]
fn rendered_report_includes_location_labels_and_guidance() {
    const CHILD: &str = "JUAN_DIAGNOSTICS_RENDER_CHILD";
    if env::var_os(CHILD).is_some() {
        let src = "first\r\nééé @\r\nlast";
        let at = src.find('@').unwrap();
        let span = Span::new(at, at + 1);
        let d = Diagnostic::error(span, "invalid character".into())
            .code("E1234")
            .label(Span::new(0, 5), "earlier location")
            .label(span, "character here")
            .help("remove the character")
            .note("additional context");
        render(&d, "sample.juan", src);
        return;
    }

    let output = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "rendered_report_includes_location_labels_and_guidance",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    // Ignore ANSI styling and layout differences between terminals.
    let mut escape = false;
    let mut report = stdout;
    report.retain(|c| {
        if c == '\x1b' {
            escape = true;
        }
        if escape {
            if c == 'm' {
                escape = false;
            }
            return false;
        }
        true
    });
    for text in [
        "E1234",
        "invalid character",
        "sample.juan:2:5",
        "ééé @",
        "earlier location",
        "character here",
        "remove the character",
        "additional context",
    ] {
        assert!(report.contains(text), "missing {text:?} in {report}");
    }
}
