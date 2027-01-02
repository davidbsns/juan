use juan_ast::{BinaryOp, UnaryOp};
use juan_bytecode::{Instruction, for_each_value_type};
use juan_types::IntType;

pub fn binary_instruction(op: BinaryOp) -> Instruction {
    match op {
        BinaryOp::Add => Instruction::Add {},
        BinaryOp::Sub => Instruction::Sub {},
        BinaryOp::Mul => Instruction::Mul {},
        BinaryOp::Div => Instruction::Div {},
        BinaryOp::Rem => Instruction::Rem {},
        BinaryOp::Eq => Instruction::Eq {},
        BinaryOp::Ne => Instruction::Ne {},
        BinaryOp::Ge => Instruction::Ge {},
        BinaryOp::Gt => Instruction::Gt {},
        BinaryOp::Le => Instruction::Le {},
        BinaryOp::Lt => Instruction::Lt {},
    }
}

pub fn unary_instruction(op: UnaryOp) -> Instruction {
    match op {
        UnaryOp::Neg => Instruction::Neg {},
        UnaryOp::Not => Instruction::Not {},
    }
}

macro_rules! define_integer_instructions {
    (
        integers { $( $int:ident => $ty:ty, $op:ident; )* }
        $($rest:tt)*
    ) => {
        pub fn integer_instruction(bits: u128, ty: IntType) -> Option<Instruction> {
            match ty {
                $(
                    IntType::$int => Some(Instruction::$op {
                        value: bits as $ty,
                    }),
                )*
                _ => None,
            }
        }

        pub fn supports_integer(ty: IntType) -> bool {
            matches!(ty, $( IntType::$int )|*)
        }
    };
}

for_each_value_type!(define_integer_instructions);
