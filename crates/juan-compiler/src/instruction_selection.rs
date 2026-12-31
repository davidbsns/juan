use juan_ast::{BinaryOp, UnaryOp};
use juan_bytecode::Instruction;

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
