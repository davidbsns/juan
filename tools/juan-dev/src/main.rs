mod ast;
mod bytecode;
mod error;
mod ir;
mod span;
mod tokens;

use std::{env, fs, process::ExitCode};

use error::DevError;
use juan_compiler::Compiler;
use juan_parser::Parser;
use juan_sema::analyzer::Analyzer;
use juan_span::Interner;

const HELP: &str = "Usage: cargo dev <command> <file> [args...]

  tokens                 Show raw tokens, including whitespace, with byte ranges and text
  ast                    Print the parsed expression tree
  ir                     Show typed locals, basic blocks and source byte ranges
  bytecode               Disassemble each compiled function
  check                  Check syntax and semantics without emitting bytecode
  span <start> <length>  Highlight a byte range (zero-based)";

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["help" | "--help" | "-h"] => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        ["tokens", file] => with_file(file, |input| {
            tokens::print(input);
            Ok(())
        }),
        ["span", file, start, len] => with_file(file, |input| span::run(file, input, start, len)),
        ["ast", file] => with_file(file, |input| {
            let (parsed, interner) = parse(input)?;
            ast::print(&parsed, &interner);
            Ok(())
        }),
        ["ir", file] => with_file(file, |input| {
            let (parsed, mut interner) = parse(input)?;
            let semantic = Analyzer::new(&parsed, &mut interner).analyze()?;
            let module = juan_ir::lower(semantic, &mut interner);
            ir::print(&module, &interner);
            Ok(())
        }),
        ["bytecode", file] => with_file(file, |input| {
            let (parsed, mut interner) = parse(input)?;
            let semantic = Analyzer::new(&parsed, &mut interner).analyze()?;
            let module = juan_ir::lower(semantic, &mut interner);
            bytecode::print(&Compiler::new().compile(module, &interner)?)
        }),
        ["check", file] => with_file(file, |input| {
            let (parsed, mut interner) = parse(input)?;
            let module = Analyzer::new(&parsed, &mut interner).analyze()?;
            println!(
                "Checked {} ({} functions)",
                parsed.decl.path.to_dotted_format(&interner),
                module.functions.len()
            );
            Ok(())
        }),
        _ => {
            eprintln!("{HELP}");
            ExitCode::FAILURE
        }
    }
}

fn parse(input: &str) -> Result<(juan_ast::ParsedModule, Interner), DevError> {
    let mut interner = Interner::new();
    let parsed = Parser::new(input, &mut interner)?.parse()?;
    Ok((parsed, interner))
}

fn with_file(file: &str, run: impl FnOnce(&str) -> Result<(), DevError>) -> ExitCode {
    let input = match fs::read_to_string(file) {
        Ok(input) => input,
        Err(err) => {
            eprintln!("{file}: {err}");
            return ExitCode::FAILURE;
        }
    };
    match run(&input) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            err.report(file, &input);
            ExitCode::FAILURE
        }
    }
}
