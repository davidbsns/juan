use std::fs;
use std::path::Path;

use juan_diagnostics::render::render;
use juan_lang::compile;
use juan_lang::error::JuanError;
use juan_vm::VM;

fn run(input: &str) -> Result<(), JuanError> {
    let module = compile(input)?;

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

    if let Err(err) = result {
        match err.into_diagnostic() {
            Ok(diagnostic) => render(&diagnostic, &path.to_string_lossy(), &input),
            Err(err) => eprintln!("{err}"),
        }
    }
}
