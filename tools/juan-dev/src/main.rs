mod ast;
mod bytecode;
mod error;
mod span;
mod tokens;

use std::{env, fs, process::ExitCode};

use error::DevError;
use juan_compiler::Compiler;
use juan_lexer::Lexer;
use juan_parser::Parser;
use juan_sema::analyzer::Analyzer;

const HELP: &str = "Usage: cargo dev <command> <file> [args...]

  tokens                 Show byte ranges, token kinds and source text
  ast                    Print the parsed expression tree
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
        ["tokens", file] => with_file(file, tokens::run),
        ["span", file, start, len] => with_file(file, |input| span::run(file, input, start, len)),
        ["ast", file] => with_file(file, |input| {
            ast::print(&parse(input)?, input);
            Ok(())
        }),
        ["bytecode", file] => with_file(file, |input| {
            let parsed = parse(input)?;
            let module = Analyzer::new(&parsed, input).analyze()?;
            bytecode::print(&Compiler::new().compile(module, input)?)
        }),
        ["check", file] => with_file(file, |input| {
            let parsed = parse(input)?;
            let module = Analyzer::new(&parsed, input).analyze()?;
            println!(
                "Checked {} ({} functions)",
                parsed.decl.path_span.text(input),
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

fn parse(input: &str) -> Result<juan_ast::ParsedModule, DevError> {
    let mut lexer = Lexer::new(input);
    Ok(Parser::new(&mut lexer)?.parse()?)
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
