use std::collections::HashMap;

use index_vec::IndexVec;
use juan_bytecode::{Chunk, CompiledModule, Instruction, Opcode};
use juan_types::{FunctionId, ModuleId};

use crate::{
    call_frame::CallFrame,
    error::VMError,
    stack::Stack,
    value::{Value, push_instruction},
};

pub struct VM {
    modules: IndexVec<ModuleId, CompiledModule>,
    modules_lookup: HashMap<String, ModuleId>,
}

mod call_frame;
pub mod error;
mod operations;
mod stack;
pub mod value;

impl Default for VM {
    fn default() -> Self {
        Self::new()
    }
}

impl VM {
    pub fn new() -> Self {
        Self {
            modules: IndexVec::new(),
            modules_lookup: HashMap::new(),
        }
    }

    pub fn load(&mut self, module: CompiledModule) -> Result<(), VMError> {
        if self.modules_lookup.contains_key(&module.name) {
            return Err(VMError::ModuleAlreadyLoaded(module.name));
        }

        let name = module.name.clone();
        let id = self.modules.push(module);
        self.modules_lookup.insert(name, id);

        Ok(())
    }

    fn get_module(&self, module_name: &str) -> Result<(&ModuleId, &CompiledModule), VMError> {
        let Some(module_id) = self.modules_lookup.get(module_name) else {
            return Err(VMError::ModuleNotFound(module_name.to_string()));
        };

        let Some(module) = self.modules.get(*module_id) else {
            return Err(VMError::ModuleNotFound(module_name.to_string()));
        };

        Ok((module_id, module))
    }

    pub fn call(&mut self, func_name: String) -> Result<Value, VMError> {
        let Some((module_name, func_name)) = func_name.rsplit_once(".") else {
            return Err(VMError::InvalidFunctionPath(func_name));
        };

        let (module_id, module) = self.get_module(module_name)?;

        let Some(func_id) = module.lookup.get(func_name) else {
            return Err(VMError::FunctionNotFound {
                module: module_name.to_string(),
                name: func_name.to_string(),
            });
        };

        let Some(function) = module.functions.get(*func_id) else {
            return Err(VMError::FunctionNotFound {
                module: module_name.to_string(),
                name: func_name.to_string(),
            });
        };

        let expected = function.signature.parameter_types.len() as u32;
        let arg_count = 0;

        if arg_count != expected {
            return Err(VMError::ArityMismatch {
                expected,
                got: arg_count,
            });
        }

        let mut stack = Stack::new();
        let mut call_frames: Vec<CallFrame> = Vec::new();

        stack.ensure_len(function.local_count as usize);

        call_frames.push(CallFrame {
            module_id: *module_id,
            function_id: *func_id,
            ip: 0,
            stack_base: 0,
        });

        while let Some(call_frame) = call_frames.last_mut() {
            let bytes = self
                .get_chunk(call_frame.function_id, call_frame.module_id)?
                .bytes();

            let mut remaining = bytes
                .get(call_frame.ip..)
                .ok_or(VMError::UnexpectedEndOfBytecode(call_frame.ip))?;

            let instruction =
                Instruction::decode(&mut remaining).map_err(|source| VMError::Instruction {
                    offset: call_frame.ip,
                    source,
                })?;

            call_frame.ip = bytes.len() - remaining.len();

            match instruction {
                inst @ push_instruction!() => {
                    stack.push(Value::from_push(inst).unwrap());
                }

                Instruction::Jump { target } => {
                    self.jump(&mut call_frame.ip, target, bytes.len())?;
                }

                Instruction::JumpIfFalse { target } => {
                    if !stack.pop_bool()? {
                        self.jump(&mut call_frame.ip, target, bytes.len())?;
                    }
                }

                Instruction::JumpIfTrue { target } => {
                    if stack.pop_bool()? {
                        self.jump(&mut call_frame.ip, target, bytes.len())?;
                    }
                }

                Instruction::Call {
                    function,
                    arguments,
                } => {
                    let func_id = FunctionId::from_raw(function);

                    let stack_base = stack
                        .len()
                        .checked_sub(arguments as usize)
                        .ok_or(VMError::StackUnderflow)?;

                    let module_id = call_frame.module_id;

                    let Some(module) = self.modules.get(module_id) else {
                        return Err(VMError::InvalidModuleId(module_id));
                    };

                    let Some(function) = module.functions.get(func_id) else {
                        return Err(VMError::InvalidFunctionId(func_id));
                    };

                    let expected = function.signature.parameter_types.len() as u32;

                    if arguments != expected {
                        return Err(VMError::ArityMismatch {
                            expected,
                            got: arguments,
                        });
                    }

                    stack.ensure_len(stack_base + function.local_count as usize);

                    call_frames.push(CallFrame {
                        module_id,
                        function_id: func_id,
                        ip: 0,
                        stack_base,
                    });
                }

                Instruction::LoadLocal { slot } => {
                    let pos = call_frame.stack_base + slot as usize;
                    let value = stack.load(pos)?;

                    stack.push(value);
                }

                Instruction::StoreLocal { slot } => {
                    let pos = call_frame.stack_base + slot as usize;
                    let value = stack.pop()?;

                    stack.store(pos, value)?;
                }

                Instruction::Pop {} => {
                    stack.pop()?;
                }

                Instruction::Neg {} => {
                    let operand = stack.pop()?;
                    stack.push(operand.negate()?);
                }

                Instruction::Not {} => {
                    let operand = stack.pop_bool()?;
                    stack.push(Value::Bool(!operand));
                }

                inst @ (Instruction::Add {}
                | Instruction::Sub {}
                | Instruction::Mul {}
                | Instruction::Div {}
                | Instruction::Rem {}) => {
                    let (lhs, rhs) = stack.pop_pair()?;
                    stack.push(lhs.arithmetic(inst.opcode(), rhs)?);
                }

                inst @ (Instruction::Eq {} | Instruction::Ne {}) => {
                    let (lhs, rhs) = stack.pop_pair()?;

                    if lhs.kind() != rhs.kind() {
                        return Err(VMError::InvalidOperandType {
                            expected: rhs.kind(),
                            got: lhs.kind(),
                        });
                    }

                    let equal = lhs == rhs;
                    let op = inst.opcode();

                    let result = match op {
                        Opcode::Eq => equal,
                        Opcode::Ne => !equal,
                        _ => unreachable!(),
                    };

                    stack.push(Value::Bool(result));
                }

                inst @ (Instruction::Ge {}
                | Instruction::Gt {}
                | Instruction::Le {}
                | Instruction::Lt {}) => {
                    let (lhs, rhs) = stack.pop_pair()?;
                    stack.push(Value::Bool(lhs.compare(inst.opcode(), rhs)?));
                }

                Instruction::Return {} => {
                    let frame = call_frames.pop().ok_or(VMError::CallFrameUnderflow)?;
                    let value = stack.pop_frame(frame.stack_base)?;

                    if call_frames.is_empty() {
                        return Ok(value);
                    }

                    stack.push(value);
                }
            }
        }

        Ok(Value::Unit)
    }
}

impl VM {
    fn get_chunk(&self, func_id: FunctionId, module_id: ModuleId) -> Result<&Chunk, VMError> {
        Ok(&self
            .modules
            .get(module_id)
            .ok_or(VMError::InvalidModuleId(module_id))?
            .functions
            .get(func_id)
            .ok_or(VMError::InvalidFunctionId(func_id))?
            .chunk)
    }

    fn jump(&self, ip: &mut usize, target: u32, len: usize) -> Result<(), VMError> {
        let target = target as usize;

        if target >= len {
            return Err(VMError::InvalidJumpTarget { target, len });
        }

        *ip = target;
        Ok(())
    }
}
