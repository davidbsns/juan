use ariadne::{Config, IndexType, Report, ReportKind, Source};
use juan_span::Span;

pub enum Severity {
    Advice,
    Error,
    Warning,
}

pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub primary_span: Span,
    pub code: Option<&'static str>,
    pub labels: Vec<Label>,
    pub help: Option<&'static str>,
    pub notes: Vec<&'static str>,
}

impl Diagnostic {
    pub fn error(primary_span: Span, message: String) -> Self {
        Self {
            severity: Severity::Error,
            primary_span,
            message,
            code: None,
            labels: Vec::new(),
            help: None,
            notes: Vec::new(),
        }
    }

    pub fn code(mut self, code: &'static str) -> Self {
        self.code = Some(code);
        self
    }

    pub fn label(mut self, span: Span, message: &str) -> Self {
        self.labels.push(Label {
            span,
            message: message.to_string(),
        });
        self
    }

    pub fn help(mut self, message: &'static str) -> Self {
        self.help = Some(message);
        self
    }

    pub fn note(mut self, message: &'static str) -> Self {
        self.notes.push(message);
        self
    }
}

pub struct Label {
    pub span: Span,
    pub message: String,
}

pub trait IntoDiagnostic {
    fn into_diagnostic(self, span: Span) -> Diagnostic;
}

pub fn render(diagnostic: &Diagnostic, filename: &str, source: &str) {
    let kind = match diagnostic.severity {
        Severity::Advice => ReportKind::Advice,
        Severity::Warning => ReportKind::Warning,
        Severity::Error => ReportKind::Error,
    };

    let config = Config::new().with_index_type(IndexType::Byte);

    let mut report = Report::build(kind, (filename, diagnostic.primary_span.range()))
        .with_config(config)
        .with_message(diagnostic.message.clone());

    if let Some(code) = diagnostic.code.clone() {
        report = report.with_code(code);
    }

    if let Some(help) = diagnostic.help.clone() {
        report = report.with_help(help);
    }

    for label in &diagnostic.labels {
        let label =
            ariadne::Label::new((filename, label.span.range())).with_message(&label.message);

        report = report.with_label(label);
    }

    for note in &diagnostic.notes {
        report = report.with_note(note);
    }

    report
        .finish()
        .print((filename, Source::from(source)))
        .unwrap();
}
