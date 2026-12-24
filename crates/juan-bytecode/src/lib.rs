use std::collections::HashMap;

pub use juan_ast::SyntaxTree;
use num_enum::TryFromPrimitive;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TryFromPrimitive)]
pub enum Opcode {
    PushInt,
    PushUnit,
    PushBool,
    LoadLocal,
    StoreLocal,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Neg,
    Not,
    Eq,
    Ne,
    Ge,
    Gt,
    Le,
    Lt,
    Pop,
    Call,
    Jump,
    JumpIfTrue,
    JumpIfFalse,
    Return,
}

#[derive(Debug, Clone, Eq, PartialEq, PartialOrd, Ord)]
pub struct Chunk {
    bytes: Vec<u8>,
    generation: u32,
}

impl Chunk {
    pub fn new() -> Self {
        Self {
            bytes: vec![],
            generation: 1,
        }
    }

    pub fn write_opcode(&mut self, op: Opcode) {
        self.bytes.push(op as u8);
    }

    pub fn emit_jump(&mut self, op: Opcode) -> usize {
        self.write_opcode(op);

        let offset = self.bytes.len();
        self.write_u32(0);

        offset
    }

    pub fn patch_jump(&mut self, offset: usize) {
        let target = self.bytes.len() as u32;
        self.bytes[offset..offset + 4].copy_from_slice(&target.to_le_bytes());
    }

    pub fn write_i32(&mut self, value: i32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_u8(&mut self, value: u8) {
        self.bytes.push(value);
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

#[derive(Debug)]
pub enum Type {
    I32,
    Bool,
    Unit,
}

#[derive(Debug)]
pub struct FunctionSignature {
    pub parameter_types: Vec<Type>,
    pub return_type: Type,
}

#[derive(Debug)]
pub struct CompiledFunction {
    pub name: String,
    pub chunk: Chunk,
    pub signature: FunctionSignature,
    pub local_count: u32,
}

#[derive(Debug)]
pub struct CompiledModule {
    pub name: String,
    pub functions: Vec<CompiledFunction>,
    pub lookup: HashMap<String, u32>,
}
