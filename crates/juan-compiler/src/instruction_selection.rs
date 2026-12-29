use juan_ast::{Op, UnaryOp};
use juan_bytecode::Instruction;

pub fn binary_instruction(op: Op) -> Instruction {
    match op {
        Op::Add => Instruction::Add {},
        Op::Sub => Instruction::Sub {},
        Op::Mul => Instruction::Mul {},
        Op::Div => Instruction::Div {},
        Op::Rem => Instruction::Rem {},
        Op::Eq => Instruction::Eq {},
        Op::Ne => Instruction::Ne {},
        Op::Ge => Instruction::Ge {},
        Op::Gt => Instruction::Gt {},
        Op::Le => Instruction::Le {},
        Op::Lt => Instruction::Lt {},
    }
}

pub fn unary_instruction(op: UnaryOp) -> Instruction {
    match op {
        UnaryOp::Neg => Instruction::Neg {},
        UnaryOp::Not => Instruction::Not {},
    }
}
