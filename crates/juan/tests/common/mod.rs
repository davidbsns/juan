use juan_lang::{VM, Value, compile, error::JuanError};

pub fn run(input: &str) -> Result<Value, JuanError> {
    let module = compile(input)?;

    let mut vm = VM::new();
    vm.load(module)?;

    let value = vm.call("test.main".to_string())?;

    Ok(value)
}
