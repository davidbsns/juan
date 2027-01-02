use juan_types::TypeKind;

use crate::{error::VMError, value::Value};

#[derive(Debug, Default)]
pub(super) struct Stack {
    values: Vec<Value>,
}

impl Stack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, value: Value) {
        self.values.push(value);
    }

    pub fn pop(&mut self) -> Result<Value, VMError> {
        self.values.pop().ok_or(VMError::StackUnderflow)
    }

    /// (lhs, rhs)
    pub fn pop_pair(&mut self) -> Result<(Value, Value), VMError> {
        let rhs = self.pop()?;
        let lhs = self.pop()?;

        Ok((lhs, rhs))
    }

    pub fn pop_bool(&mut self) -> Result<bool, VMError> {
        match self.pop()? {
            Value::Bool(value) => Ok(value),
            invalid => Err(VMError::InvalidOperandType {
                expected: TypeKind::Bool,
                got: invalid.kind(),
            }),
        }
    }

    pub fn load(&self, slot: usize) -> Result<Value, VMError> {
        self.values
            .get(slot)
            .copied()
            .ok_or(VMError::InvalidSlot(slot))
    }

    pub fn store(&mut self, slot: usize, value: Value) -> Result<(), VMError> {
        let dest = self
            .values
            .get_mut(slot)
            .ok_or(VMError::InvalidSlot(slot))?;

        *dest = value;
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn ensure_len(&mut self, len: usize) {
        if self.values.len() < len {
            self.values.resize(len, Value::Unit);
        }
    }

    pub fn truncate(&mut self, len: usize) {
        self.values.truncate(len);
    }

    pub fn pop_frame(&mut self, base: usize) -> Result<Value, VMError> {
        if self.len() <= base {
            return Err(VMError::StackUnderflow);
        }

        let value = self.pop()?;
        self.truncate(base);

        Ok(value)
    }
}
