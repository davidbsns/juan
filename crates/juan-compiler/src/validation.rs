use juan_diagnostics::error::SpannedError;
use juan_ir::{MachineType, Module};
use juan_span::Span;
use juan_types::TypeKind;

use crate::{
    error::{CompileResult, CompilerError},
    instruction_selection::supports_integer,
};

fn validate_type(ty: MachineType, span: Span) -> CompileResult<()> {
    let unsupported = match ty {
        MachineType::Int(ty) if supports_integer(ty) => return Ok(()),
        MachineType::Bool | MachineType::Unit => return Ok(()),

        MachineType::Int(ty) => TypeKind::Int(ty),
        MachineType::Float(ty) => TypeKind::Float(ty),
    };

    Err(SpannedError {
        kind: CompilerError::UnsupportedType(unsupported),
        span,
    })
}

pub(super) fn validate_module(module: &Module) -> CompileResult<()> {
    for function in &module.functions {
        validate_type(function.return_type, function.return_type_span)?;

        for local in &function.locals {
            validate_type(local.ty, local.span)?;
        }
    }

    Ok(())
}
