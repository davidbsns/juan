use juan_ast::{BinaryOp, UnaryOp};
use juan_diagnostics::{
    error::SpannedError,
    render::{Diagnostic, IntoDiagnostic},
};
use juan_span::Span;
use juan_types::TypeKind;
use thiserror::Error;

pub type SemaResult<T> = Result<T, SpannedError<SemaError>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticType {
    Known(TypeKind),
    Integer,
}

impl std::fmt::Display for DiagnosticType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Known(ty) => write!(f, "`{ty}`"),
            Self::Integer => f.write_str("integer"),
        }
    }
}

#[derive(Error, Debug)]
pub enum SemaError {
    #[error("unknown type: {0}")]
    UnknownType(String),

    #[error("duplicate function name: {0}")]
    DuplicateFunctionName(String),

    #[error("duplicate variable name in scope: {0}")]
    DuplicateVariableName(String),

    #[error("unknown function: {0}")]
    UnknownFunction(String),

    #[error("undefined variable: {0}")]
    UndefinedVariable(String),

    #[error("invalid call target")]
    InvalidCallee,

    #[error("function {name}: expected {expected} arguments, got {actual}")]
    ArgumentCountMismatch {
        name: String,
        expected: u32,
        actual: u32,
    },

    #[error("duplicate parameter name: {0}")]
    DuplicateParameterName(String),

    #[error("operator `{}` does not support operands of type `{ty}`", binary_symbol(*.op))]
    InvalidBinaryOperator { op: BinaryOp, ty: TypeKind },

    #[error("expected {expected}, found {found}")]
    TypeMismatch {
        expected: DiagnosticType,
        found: DiagnosticType,
    },

    #[error("cannot infer type")]
    CannotInfer,

    #[error("missing `else` branch")]
    MissingElse,

    #[error("integer literal is out of range for `{ty}`")]
    IntegerOutOfRange { ty: TypeKind },

    #[error("operator `{}` does not support operands of type `{ty}`", unary_symbol(*.op))]
    InvalidUnaryOperator { op: UnaryOp, ty: TypeKind },
}

fn unary_symbol(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Neg => "-",
        UnaryOp::Not => "!",
    }
}

fn binary_symbol(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Sub => "-",
        BinaryOp::Mul => "*",
        BinaryOp::Div => "/",
        BinaryOp::Rem => "%",
        BinaryOp::Eq => "==",
        BinaryOp::Ne => "!=",
        BinaryOp::Ge => ">=",
        BinaryOp::Gt => ">",
        BinaryOp::Le => "<=",
        BinaryOp::Lt => "<",
    }
}

impl IntoDiagnostic for SemaError {
    fn into_diagnostic(self, span: Span) -> Diagnostic {
        let msg = self.to_string();

        match self {
            Self::UnknownType(ty) => Diagnostic::error(span, msg)
                .code("E0208")
                .label(span, &format!("unrecognized type `{ty}`"))
                .help("Use a supported type such as `i32` or `bool`."),

            Self::DuplicateFunctionName(name) => Diagnostic::error(span, msg).code("E0202").label(
                span,
                &format!("function `{name}` is already defined in this module"),
            ),

            Self::DuplicateVariableName(name) => Diagnostic::error(span, msg)
                .code("E0203")
                .label(span, &format!("`{name}` already exists in this scope"))
                .help("Rename the binding or move it to a new block."),

            Self::UndefinedVariable(name) => Diagnostic::error(span, msg)
                .code("E0204")
                .label(span, &format!("no variable named `{name}` in scope")),

            Self::InvalidCallee => Diagnostic::error(span, msg)
                .code("E0206")
                .label(span, "expected a function identifier")
                .help("Only direct function calls are supported here."),

            Self::ArgumentCountMismatch {
                name,
                expected,
                actual,
            } => Diagnostic::error(span, msg).code("E0207").label(
                span,
                &format!("`{name}` takes {expected} arguments, not {actual}"),
            ),

            Self::UnknownFunction(name) => Diagnostic::error(span, msg)
                .code("E0205")
                .label(span, &format!("no function named `{name}` in this module")),

            Self::DuplicateParameterName(name) => Diagnostic::error(span, msg).code("E0201").label(
                span,
                &format!("parameter `{name}` is already declared in this signature"),
            ),

            Self::InvalidBinaryOperator { op, .. } => {
                let requirement = match op {
                    BinaryOp::Eq | BinaryOp::Ne => {
                        "expected two integers or two booleans of the same type"
                    }
                    _ => "expected two integers of the same type",
                };
                Diagnostic::error(span, msg)
                    .code("E0209")
                    .label(span, requirement)
            }

            Self::TypeMismatch { found, .. } => Diagnostic::error(span, msg)
                .code("E0210")
                .label(span, &format!("found {found} here")),

            Self::CannotInfer => Diagnostic::error(span, msg)
                .code("E0215")
                .label(span, "the type of this expression is unclear")
                .help("Add a type annotation to specify the intended type."),

            Self::MissingElse => Diagnostic::error(span, msg)
                .code("E0212")
                .label(span, "this `if` must produce a value on both paths")
                .help("Add an `else` branch that produces a compatible value."),

            Self::IntegerOutOfRange { ty } => Diagnostic::error(span, msg)
                .code("E0213")
                .label(span, &format!("this value cannot be represented as `{ty}`")),

            Self::InvalidUnaryOperator { op, .. } => {
                let requirement = match op {
                    UnaryOp::Neg => "expected a signed integer or floating-point value",
                    UnaryOp::Not => "expected a boolean value",
                };
                Diagnostic::error(span, msg)
                    .code("E0211")
                    .label(span, requirement)
            }
        }
    }
}
