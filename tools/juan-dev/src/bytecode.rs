use crate::error::DevError;
use juan_bytecode::{CompiledModule, Instruction};

pub fn print(module: &CompiledModule) -> Result<(), DevError> {
    println!("Module {}", module.name);
    for (id, f) in module.functions.iter().enumerate() {
        let bytes = f.chunk.bytes();
        let params = f
            .signature
            .parameter_types
            .iter()
            .map(|ty| module.types[*ty].to_string())
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "\n#{id} {} [{params}] -> {}  ({} locals, {} bytes)",
            f.name,
            module.types[f.signature.return_type],
            f.local_count,
            bytes.len()
        );
        let mut remaining = bytes;
        while !remaining.is_empty() {
            let offset = bytes.len() - remaining.len();
            let (op, operands) =
                decode(&mut remaining, module).ok_or_else(|| DevError::Instruction {
                    function: f.name.clone(),
                    offset,
                })?;
            let name = format!("{op:?}");
            println!("  {offset:04}  {name:<14}{operands}");
        }
    }
    Ok(())
}

fn decode(bytes: &mut &[u8], module: &CompiledModule) -> Option<(juan_bytecode::Opcode, String)> {
    use Instruction::*;
    let instruction = Instruction::decode(bytes).ok()?;
    let operands = match instruction {
        PushI8 { value } => value.to_string(),
        PushI16 { value } => value.to_string(),
        PushI32 { value } => value.to_string(),
        PushI64 { value } => value.to_string(),
        PushU8 { value } => value.to_string(),
        PushU16 { value } => value.to_string(),
        PushU32 { value } => value.to_string(),
        PushU64 { value } => value.to_string(),
        PushBool { value } => (value != 0).to_string(),
        LoadLocal { slot } | StoreLocal { slot } => format!("slot {slot}"),
        Jump { target } | JumpIfTrue { target } | JumpIfFalse { target } => {
            format!("-> {target:04}")
        }
        Call {
            function,
            arguments,
        } => {
            let callee = module.functions.get(function as usize)?;
            format!("#{function} {} ({arguments} args)", callee.name)
        }
        PushUnit {}
        | Add {}
        | Sub {}
        | Mul {}
        | Div {}
        | Rem {}
        | Neg {}
        | Not {}
        | Eq {}
        | Ne {}
        | Ge {}
        | Gt {}
        | Le {}
        | Lt {}
        | Pop {}
        | Return {} => String::new(),
    };
    Some((instruction.opcode(), operands))
}
