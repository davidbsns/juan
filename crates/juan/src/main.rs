use std::fs;
use std::path::Path;

use juan_compiler::Compiler;
use juan_diagnostics::render::render;
use juan_lexer::Lexer;
use juan_parser::Parser;
use juan_vm::VM;

mod error;

use crate::error::JuanError;

fn run(input: &str) -> Result<(), JuanError> {
    let mut lexer = Lexer::new(input);
    let module = Parser::new(&mut lexer)?.parse()?;

    let compiler = Compiler::new();

    let module = compiler.compile(&module, input)?;

    let mut vm = VM::new();
    vm.load(module)?;

    let value = vm.call("math.main".to_string())?;
    println!("{:?}", value);

    Ok(())
}

fn main() {
    let path = Path::new("./samples/math.juan");
    let input = fs::read_to_string(path).expect("Invalid input");

    let result = run(&input);

    match result {
        Err(JuanError::Parser(err)) => {
            let diagnostic = err.into_diagnostic();

            render(&diagnostic, &path.to_string_lossy(), &input);
        }
        Err(JuanError::Compiler(err)) => {
            let diagnostic = err.into_diagnostic();

            render(&diagnostic, &path.to_string_lossy(), &input);
        }
        Err(err) => eprintln!("{err}"),
        Ok(_) => (),
    }
}
