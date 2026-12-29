use std::collections::HashMap;

use num_enum::TryFromPrimitive;
use serde::{Deserialize, Serialize};

use crate::error::{DecodeError, EncodeError};

pub mod error;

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

#[derive(Debug, Clone, Eq, PartialEq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Chunk {
    bytes: Vec<u8>,
    generation: u32,
}

impl Default for Chunk {
    fn default() -> Self {
        Self::new()
    }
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

#[derive(Debug, Serialize, Deserialize)]
pub enum Type {
    I32,
    Bool,
    Unit,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FunctionSignature {
    pub parameter_types: Vec<Type>,
    pub return_type: Type,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CompiledFunction {
    pub name: String,
    pub chunk: Chunk,
    pub signature: FunctionSignature,
    pub local_count: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CompiledModule {
    pub name: String,
    pub functions: Vec<CompiledFunction>,

    #[serde(skip)]
    pub lookup: HashMap<String, u32>,
}

const MAGIC: &[u8; 4] = b"JUAN";
const FORMAT_VERSION: u16 = 1;

impl CompiledModule {
    pub fn to_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        let mut bytes = Vec::new();

        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&FORMAT_VERSION.to_le_bytes());

        postcard::to_extend(self, &mut bytes)?;

        Ok(bytes)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let bytes = bytes
            .strip_prefix(MAGIC)
            .ok_or(DecodeError::InvalidHeader)?;

        let (version, payload) = bytes
            .split_first_chunk::<{ size_of_val(&FORMAT_VERSION) }>()
            .ok_or(DecodeError::InvalidHeader)?;

        let version = u16::from_le_bytes(*version);

        if version != FORMAT_VERSION {
            return Err(DecodeError::UnsupportedVersion(version));
        }

        let mut module: Self = postcard::from_bytes(payload)?;

        for (id, func) in module.functions.iter().enumerate() {
            module.lookup.insert(func.name.clone(), id as u32);
        }

        Ok(module)
    }
}
