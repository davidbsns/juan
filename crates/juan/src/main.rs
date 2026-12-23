use std::fs;
use std::path::Path;

use juan_compiler::Compiler;
use juan_lexer::Lexer;
use juan_parser::Parser;
use juan_vm::VM;

use crate::error::JuanError;

mod error;

fn run() -> Result<(), JuanError> {
    let path = Path::new("./samples/math.juan");
    let input = fs::read_to_string(path).expect("Invalid input");

    let mut lexer = Lexer::new(input.as_str());
    let module = Parser::new(&mut lexer).parse()?;

    let compiler = Compiler::new();

    let module = compiler.compile(&module, input.as_str())?;
    compiler.emit(&module)?;

    let mut vm = VM::new();
    vm.load(module)?;

    let value = vm.call("math.calculate".to_string())?;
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
