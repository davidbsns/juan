use crate::error::DevError;
use juan_bytecode::{CompiledModule, Opcode};

pub fn print(module: &CompiledModule) -> Result<(), DevError> {
    println!("Module {}", module.name);
    for (id, f) in module.functions.iter().enumerate() {
        let bytes = f.chunk.bytes();
        let params = f
            .signature
            .parameter_types
            .iter()
            .map(|ty| module.types[ty.0 as usize].to_string())
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "\n#{id} {} [{params}] -> {}  ({} locals, {} bytes)",
            f.name,
            module.types[f.signature.return_type.0 as usize],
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

fn read<const N: usize>(bytes: &mut &[u8]) -> Option<[u8; N]> {
    let (value, rest) = bytes.split_first_chunk()?;
    *bytes = rest;
    Some(*value)
}

fn decode(bytes: &mut &[u8], module: &CompiledModule) -> Option<(Opcode, String)> {
    use Opcode::*;
    let op = Opcode::try_from(read::<1>(bytes)?[0]).ok()?;
    let operands = match op {
        PushInt => i32::from_le_bytes(read(bytes)?).to_string(),
        PushBool => (read::<1>(bytes)?[0] != 0).to_string(),
        LoadLocal | StoreLocal => format!("slot {}", u32::from_le_bytes(read(bytes)?)),
        Jump | JumpIfTrue | JumpIfFalse => format!("-> {:04}", u32::from_le_bytes(read(bytes)?)),
        Call => {
            let id = u32::from_le_bytes(read(bytes)?);
            let count = u32::from_le_bytes(read(bytes)?);
            let callee = module.functions.get(id as usize)?;
            format!("#{id} {} ({count} args)", callee.name)
        }
        PushUnit | Add | Sub | Mul | Div | Rem | Neg | Not | Eq | Ne | Ge | Gt | Le | Lt | Pop
        | Return => String::new(),
    };
    Some((op, operands))
}
