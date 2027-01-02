use index_vec::IndexVec;
use juan_bytecode::Instruction as BytecodeInstruction;
use juan_bytecode::{Chunk, JumpKind};
use juan_ir::{
    BasicBlock, BlockId, Function, InstructionKind, Operand, Rvalue, Terminator, TerminatorKind,
};
use juan_ir::{Constant, Instruction as IrInstruction};
use juan_types::IntType;

use crate::instruction_selection::{binary_instruction, unary_instruction};

pub(crate) struct FunctionCompiler<'a> {
    chunk: Chunk,
    function: &'a Function,
    block_offsets: IndexVec<BlockId, usize>,
    pending_jumps: Vec<(usize, BlockId)>,
}

impl<'a> FunctionCompiler<'a> {
    pub fn new(function: &'a Function) -> Self {
        Self {
            chunk: Chunk::new(),
            function,
            block_offsets: IndexVec::new(),
            pending_jumps: Vec::new(),
        }
    }

    pub fn compile(mut self) -> Chunk {
        for block in &self.function.blocks {
            self.block_offsets.push(self.chunk.bytes().len());
            self.compile_block(block);
        }

        for (offset, target) in self.pending_jumps {
            let target = self.block_offsets[target];
            self.chunk.patch_jump(offset, target as u32);
        }

        self.chunk
    }

    fn compile_constant(&mut self, constant: Constant) {
        let instruction = match constant {
            Constant::Bool(value) => BytecodeInstruction::PushBool {
                value: u8::from(value),
            },

            Constant::Int {
                bits,
                ty: IntType::I32,
            } => BytecodeInstruction::PushInt { value: bits as i32 },

            Constant::Int { .. } => todo!("unsupported integer type"),

            Constant::Unit => BytecodeInstruction::PushUnit {},
        };

        self.chunk.emit(instruction);
    }

    fn compile_operand(&mut self, operand: Operand) {
        match operand {
            Operand::Constant(constant) => self.compile_constant(constant),

            Operand::Local(local) => self
                .chunk
                .emit(BytecodeInstruction::LoadLocal { slot: local.raw() }),
        }
    }

    fn compile_rvalue(&mut self, rvalue: Rvalue) {
        match rvalue {
            Rvalue::Use(operand) => self.compile_operand(operand),

            Rvalue::Binary { op, lhs, rhs } => {
                self.compile_operand(lhs);
                self.compile_operand(rhs);
                self.chunk.emit(binary_instruction(op));
            }

            Rvalue::Unary { op, operand } => {
                self.compile_operand(operand);
                self.chunk.emit(unary_instruction(op));
            }
        }
    }

    fn compile_instruction(&mut self, instruction: IrInstruction) {
        match instruction.kind {
            InstructionKind::Assign { destination, value } => {
                self.compile_rvalue(value);

                self.chunk.emit(BytecodeInstruction::StoreLocal {
                    slot: destination.raw(),
                });
            }
        }
    }

    fn compile_terminator(&mut self, terminator: &Terminator) {
        match &terminator.kind {
            TerminatorKind::Return(operand) => {
                self.compile_operand(*operand);
                self.chunk.emit(BytecodeInstruction::Return {});
            }

            TerminatorKind::Goto(block) => self.emit_jump(JumpKind::Always, *block),

            TerminatorKind::Branch {
                condition,
                then_block,
                else_block,
            } => {
                self.compile_operand(*condition);
                self.emit_jump(JumpKind::IfTrue, *then_block);
                self.emit_jump(JumpKind::Always, *else_block);
            }

            TerminatorKind::Call {
                function,
                arguments,
                destination,
                target,
            } => {
                for &arg in arguments {
                    self.compile_operand(arg);
                }

                self.chunk.emit(BytecodeInstruction::Call {
                    function: function.raw(),
                    arguments: arguments.len() as u32,
                });

                self.chunk.emit(BytecodeInstruction::StoreLocal {
                    slot: destination.raw(),
                });

                self.emit_jump(JumpKind::Always, *target);
            }
        }
    }

    fn compile_block(&mut self, block: &BasicBlock) {
        for instruction in &block.instructions {
            self.compile_instruction(*instruction);
        }

        self.compile_terminator(&block.terminator);
    }

    fn emit_jump(&mut self, kind: JumpKind, target: BlockId) {
        let offset = self.chunk.emit_jump(kind);
        self.pending_jumps.push((offset, target));
    }
}
