use juan_ir::{Constant, InstructionKind, MachineType, Module, Operand, Rvalue, TerminatorKind};
use juan_span::Interner;
use juan_types::{Signedness, TypeKind};

pub fn print(module: &Module, interner: &Interner) {
    println!("Module {}", interner.resolve(module.name));
    for (id, function) in module.functions.iter_enumerated() {
        let params = function
            .signature
            .parameter_types
            .iter()
            .enumerate()
            .map(|(i, &ty)| format!("_{i}: {}", module.types[ty]))
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "\nfn #{} {}({params}) -> {}  @{:?} {{",
            id.raw(),
            interner.resolve(function.name),
            module.types[function.signature.return_type],
            function.span.range()
        );
        for (local, decl) in function
            .locals
            .iter_enumerated()
            .skip(function.signature.parameter_types.len())
        {
            let ty = match decl.ty {
                MachineType::Int(int) => TypeKind::Int(int),
                MachineType::Float(float) => TypeKind::Float(float),
                MachineType::Bool => TypeKind::Bool,
                MachineType::Unit => TypeKind::Unit,
            };
            println!("  _{}: {ty}  @{:?}", local.raw(), decl.span.range());
        }
        for (block_id, block) in function.blocks.iter_enumerated() {
            println!("  bb{}:", block_id.raw());
            for instruction in &block.instructions {
                let InstructionKind::Assign { destination, value } = instruction.kind;
                let rhs = match value {
                    Rvalue::Use(arg) => operand(arg),
                    Rvalue::Unary { op, operand: arg } => format!("{op:?}({})", operand(arg)),
                    Rvalue::Binary { op, lhs, rhs } => {
                        format!("{op:?}({}, {})", operand(lhs), operand(rhs))
                    }
                };
                println!(
                    "    _{} = {rhs}  @{:?}",
                    destination.raw(),
                    instruction.span.range()
                );
            }
            let term = &block.terminator;
            let text = match &term.kind {
                TerminatorKind::Return(arg) => format!("return {}", operand(*arg)),
                TerminatorKind::Goto(target) => format!("goto bb{}", target.raw()),
                TerminatorKind::Branch {
                    condition,
                    then_block,
                    else_block,
                } => format!(
                    "branch {} -> true: bb{}, false: bb{}",
                    operand(*condition),
                    then_block.raw(),
                    else_block.raw()
                ),
                TerminatorKind::Call {
                    function,
                    arguments,
                    destination,
                    target,
                } => {
                    let name = interner.resolve(module.functions[*function].name);
                    let args = arguments
                        .iter()
                        .copied()
                        .map(operand)
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!(
                        "_{} = call #{} {name}({args}) -> bb{}",
                        destination.raw(),
                        function.raw(),
                        target.raw()
                    )
                }
            };
            println!("    {text}  @{:?}", term.span.range());
        }
        println!("}}");
    }
}

fn operand(arg: Operand) -> String {
    match arg {
        Operand::Local(id) => format!("_{}", id.raw()),
        Operand::Constant(Constant::Unit) => "()".into(),
        Operand::Constant(Constant::Bool(value)) => value.to_string(),
        Operand::Constant(Constant::Int { bits, ty }) => {
            let kind = TypeKind::Int(ty);
            if ty.signedness == Signedness::Signed {
                // Sign-extend the stored bit pattern at its declared width.
                let shift = u128::BITS - ty.width.bits();
                let value = ((bits << shift) as i128) >> shift;
                format!("{value}{kind}")
            } else {
                format!("{bits}{kind}")
            }
        }
    }
}
