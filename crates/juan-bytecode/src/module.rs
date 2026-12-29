use std::collections::HashMap;

use juan_sema::types::FunctionSignature;
use serde::{Deserialize, Serialize};

use crate::{
    Chunk,
    error::{DecodeError, EncodeError},
};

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
