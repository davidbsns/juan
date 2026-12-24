use std::fs;
use std::path::Path;

use juan_compiler::Compiler;
use juan_lexer::Lexer;
use juan_parser::Parser;
use juan_vm::VM;

mod error;

use crate::error::JuanError;

fn run() -> Result<(), JuanError> {
    let path = Path::new("./samples/math.juan");
    let input = fs::read_to_string(path).expect("Invalid input");

    let mut lexer = Lexer::new(input.as_str());
    let module = Parser::new(&mut lexer)?.parse()?;

    let compiler = Compiler::new();

    let module = compiler.compile(&module, input.as_str())?;

    let mut vm = VM::new();
    vm.load(module)?;

    let value = vm.call("math.main".to_string())?;
    println!("{:?}", value);

    Ok(())
}

fn main() {
    let result = run();

    match result {
        Ok(_) => (),
        Err(err) => eprintln!("{err}"),
    }
}
