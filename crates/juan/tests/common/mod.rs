use juan_lang::{VM, Value, compile, error::JuanError};

pub fn run(input: &str) -> Result<Value, JuanError> {
    let module = compile(input)?;

    let mut vm = VM::new();
    vm.load(module)?;

    let value = vm.call("test.main".to_string())?;

    Ok(value)
}

// Each integration suite compiles its own copy of this module.
#[allow(dead_code)]
#[track_caller]
pub fn parser_error(source: &str, offset: usize, text: &str) -> juan_parser::error::ParserError {
    match compile(source) {
        Err(JuanError::Parser(error)) => {
            assert_eq!(
                error.span.unpack::<usize>(),
                (offset, text.len()),
                "{source}"
            );
            assert_eq!(error.span.text(source), text, "{source}");
            error.kind
        }
        other => panic!("expected a parser error in {source:?}, got {other:?}"),
    }
}

#[allow(dead_code)]
#[track_caller]
pub fn compiler_error(
    source: &str,
    offset: usize,
    text: &str,
) -> juan_compiler::error::CompilerError {
    match compile(source) {
        Err(JuanError::Compiler(error)) => {
            assert_eq!(
                error.span.unpack::<usize>(),
                (offset, text.len()),
                "{source}"
            );
            assert_eq!(error.span.text(source), text, "{source}");
            error.kind
        }
        other => panic!("expected a compiler error in {source:?}, got {other:?}"),
    }
}
