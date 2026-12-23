use std::collections::HashMap;

use juan_bytecode::{Chunk, CompiledModule, Opcode, Type};

use crate::{call_frame::CallFrame, error::VMError, value::Value};

pub struct VM {
    modules: Vec<CompiledModule>,
    modules_lookup: HashMap<String, u32>,
}

mod call_frame;
pub mod error;
mod value;
mod vm_module;

impl VM {
    pub fn new() -> Self {
        Self {
            modules: vec![],
            modules_lookup: HashMap::new(),
        }
    }

    pub fn load(&mut self, module: CompiledModule) -> Result<(), VMError> {
        if self.modules_lookup.contains_key(&module.name) {
            return Err(VMError::ModuleAlreadyLoaded(module.name));
        }

        self.modules_lookup
            .insert(module.name.clone(), (self.modules.len()) as u32);
        self.modules.push(module);

        Ok(())
    }

    fn get_module(&self, module_name: &str) -> Result<(&u32, &CompiledModule), VMError> {
        let Some(module_id) = self.modules_lookup.get(module_name) else {
            return Err(VMError::InvalidModulePath(module_name.to_string()));
        };

        let Some(module) = self.modules.get(*module_id as usize) else {
            return Err(VMError::InvalidModulePath(module_name.to_string()));
        };

        Ok((module_id, module))
    }

    pub fn call(&mut self, func_name: String) -> Result<Value, VMError> {
        let Some((module_name, func_name)) = func_name.rsplit_once(".") else {
            return Err(VMError::InvalidFunctionPath(func_name));
        };

        let (module_id, module) = self.get_module(module_name)?;

        let Some(func_id) = module.lookup.get(func_name) else {
            return Err(VMError::InvalidFunctionName(func_name.to_string()));
        };

        let mut stack = Vec::new();
        let mut call_frames: Vec<CallFrame> = Vec::new();

        call_frames.push(CallFrame {
            module_id: *module_id,
            function_id: *func_id,
            ip: 0,
            stack_base: 0,
        });

        while let Some(call_frame) = call_frames.last_mut() {
            let chunk = self.get_chunk(call_frame.function_id, call_frame.module_id)?;

            let bytes = chunk.bytes();

            if call_frame.ip >= bytes.len() {
                return Err(VMError::UnexpectedEndOfBytecode(call_frame.ip));
            }

            let byte = bytes[call_frame.ip];
            call_frame.ip += 1;

            match Opcode::try_from(byte) {
                Ok(Opcode::PushInt) => {
                    let num = self.read_i32(&mut call_frame.ip, bytes)?;
                    stack.push(Value::I32(num));
                }

                Ok(Opcode::PushBool) => {
                    let b = self.read_u8(&mut call_frame.ip, bytes)?;
                    stack.push(Value::Bool(b != 0))
                }

                Ok(Opcode::Call) => {
                    let func_id = self.read_u32(&mut call_frame.ip, bytes)?;
                    let arg_count = self.read_u32(&mut call_frame.ip, bytes)?;

                    let stack_base = stack
                        .len()
                        .checked_sub(arg_count as usize)
                        .ok_or(VMError::StackUnderflow)?;

                    let module_id = call_frame.module_id;

                    call_frames.push(CallFrame {
                        module_id,
                        function_id: func_id,
                        ip: 0,
                        stack_base,
                    });
                }

                Ok(Opcode::LoadLocal) => {
                    let id = self.read_u32(&mut call_frame.ip, bytes)?;
                    let pos = call_frame.stack_base + id as usize;
                    let value = stack.get(pos).ok_or(VMError::InvalidSlot(pos))?;

                    stack.push(*value);
                }

                Ok(Opcode::Pop) => {
                    stack.pop().ok_or(VMError::StackUnderflow)?;
                }

                Ok(Opcode::PushUnit) => {
                    stack.push(Value::Unit);
                }

                Ok(Opcode::Neg) => {
                    let operand = self.pop_i32(&mut stack)?;

                    match operand.checked_neg() {
                        Some(i) => stack.push(Value::I32(i)),
                        None => return Err(VMError::UnaryIntegerOverflow(operand, '-')),
                    }
                }

                Ok(Opcode::Not) => {
                    let operand = self.pop_bool(&mut stack)?;
                    stack.push(Value::Bool(!operand));
                }

                Ok(op @ (Opcode::Add | Opcode::Sub | Opcode::Mul | Opcode::Div | Opcode::Rem)) => {
                    let rhs = self.pop_i32(&mut stack)?;
                    let lhs = self.pop_i32(&mut stack)?;

                    let (op_char, res) = match op {
                        Opcode::Add => ('+', lhs.checked_add(rhs)),
                        Opcode::Sub => ('-', lhs.checked_sub(rhs)),
                        Opcode::Mul => ('*', lhs.checked_mul(rhs)),
                        Opcode::Rem => {
                            if rhs == 0 {
                                return Err(VMError::RemainderByZero);
                            }

                            ('%', lhs.checked_rem(rhs))
                        }
                        Opcode::Div => {
                            if rhs == 0 {
                                return Err(VMError::DivisionByZero);
                            }

                            ('/', lhs.checked_div(rhs))
                        }
                        _ => unreachable!(),
                    };

                    match res {
                        Some(a) => stack.push(Value::I32(a)),
                        None => return Err(VMError::IntegerOverflow(lhs, rhs, op_char)),
                    }
                }

                Ok(op @ (Opcode::Eq | Opcode::Ne)) => {
                    let rhs = stack.pop().ok_or(VMError::StackUnderflow)?;
                    let equal = match rhs {
                        Value::I32(b) => self.pop_i32(&mut stack)? == b,
                        Value::Bool(b) => self.pop_bool(&mut stack)? == b,
                        Value::Unit => {
                            return Err(VMError::InvalidOperandType(Type::Unit, Type::I32));
                        }
                    };
                    let result = match op {
                        Opcode::Eq => equal,
                        Opcode::Ne => !equal,
                        _ => unreachable!(),
                    };
                    stack.push(Value::Bool(result));
                }

                Ok(op @ (Opcode::Ge | Opcode::Gt | Opcode::Le | Opcode::Lt)) => {
                    let rhs = self.pop_i32(&mut stack)?;
                    let lhs = self.pop_i32(&mut stack)?;

                    let res = match op {
                        Opcode::Gt => lhs > rhs,
                        Opcode::Ge => lhs >= rhs,
                        Opcode::Lt => lhs < rhs,
                        Opcode::Le => lhs <= rhs,
                        _ => unreachable!(),
                    };

                    stack.push(Value::Bool(res))
                }

                Ok(Opcode::Return) => {
                    let frame = call_frames.pop().ok_or(VMError::StackUnderflow)?;

                    if stack.len() <= frame.stack_base {
                        return Err(VMError::StackUnderflow);
                    }

                    let value = stack.pop().ok_or(VMError::StackUnderflow)?;
                    stack.truncate(frame.stack_base);

                    if call_frames.is_empty() {
                        return Ok(value);
                    }

                    stack.push(value);
                }

                Err(e) => return Err(VMError::TryFromPrimitiveOpcode(e)),
            }
        }

        Ok(Value::Unit)
    }
}

/*pub fn run(&mut self, id: u32) -> Result<Value, VMError> {
        let mut stack = Vec::new();
        let mut call_frames: Vec<CallFrame> = Vec::new();

        call_frames.push(CallFrame {
            function_id: id,
            ip: 0,
            stack_base: 0,
        });

        while let Some(call_frame) = call_frames.last_mut() {
            let chunk = self.get_chunk(call_frame.function_id)?;

            let bytes = chunk.bytes();

            if call_frame.ip >= bytes.len() {
                return Err(VMError::UnexpectedEndOfBytecode(call_frame.ip));
            }

            let byte = bytes[call_frame.ip];
            call_frame.ip += 1;

            match Opcode::try_from(byte) {
                Ok(Opcode::PushInt) => {
                    let num = self.read_i32(&mut call_frame.ip, bytes)?;
                    stack.push(Value::I32(num));
                }

                Ok(Opcode::Call) => {
                    let func_id = self.read_u32(&mut call_frame.ip, bytes)?;
                    let arg_count = self.read_u32(&mut call_frame.ip, bytes)?;

                    let stack_base = stack
                        .len()
                        .checked_sub(arg_count as usize)
                        .ok_or(VMError::StackUnderflow)?;

                    call_frames.push(CallFrame {
                        function_id: func_id,
                        ip: 0,
                        stack_base,
                    });
                }

                Ok(Opcode::LoadLocal) => {
                    let id = self.read_u32(&mut call_frame.ip, bytes)?;
                    let pos = call_frame.stack_base + id as usize;
                    let value = stack.get(pos).ok_or(VMError::InvalidSlot(pos))?;

                    stack.push(*value);
                }

                Ok(Opcode::Pop) => {
                    stack.pop().ok_or(VMError::StackUnderflow)?;
                }

                Ok(Opcode::PushUnit) => {
                    stack.push(Value::Unit);
                }

                Ok(Opcode::Neg) => {
                    let operand = self.pop_i32(&mut stack)?;

                    match operand.checked_neg() {
                        Some(i) => stack.push(Value::I32(i)),
                        None => return Err(VMError::UnaryIntegerOverflow(operand, '-')),
                    }
                }

                Ok(op @ (Opcode::Add | Opcode::Sub | Opcode::Mul | Opcode::Div | Opcode::Rem)) => {
                    let rhs = self.pop_i32(&mut stack)?;
                    let lhs = self.pop_i32(&mut stack)?;

                    let (op_char, res) = match op {
                        Opcode::Add => ('+', lhs.checked_add(rhs)),
                        Opcode::Sub => ('-', lhs.checked_sub(rhs)),
                        Opcode::Mul => ('*', lhs.checked_mul(rhs)),
                        Opcode::Rem => {
                            if rhs == 0 {
                                return Err(VMError::RemainderByZero);
                            }

                            ('%', lhs.checked_rem(rhs))
                        }
                        Opcode::Div => {
                            if rhs == 0 {
                                return Err(VMError::DivisionByZero);
                            }

                            ('/', lhs.checked_div(rhs))
                        }
                        _ => unreachable!(),
                    };

                    match res {
                        Some(a) => stack.push(Value::I32(a)),
                        None => return Err(VMError::IntegerOverflow(lhs, rhs, op_char)),
                    }
                }

                Ok(Opcode::Return) => {
                    let frame = call_frames.pop().ok_or(VMError::StackUnderflow)?;

                    if stack.len() <= frame.stack_base {
                        return Err(VMError::StackUnderflow);
                    }

                    let value = stack.pop().ok_or(VMError::StackUnderflow)?;
                    stack.truncate(frame.stack_base);

                    if call_frames.is_empty() {
                        return Ok(value);
                    }

                    stack.push(value);
                }

                Err(e) => return Err(VMError::TryFromPrimitiveOpcode(e)),
            }
        }

        Ok(Value::Unit)
    }
}*/

impl VM {
    fn fetch_4_bytes(&self, ip: &mut usize, bytes: &[u8]) -> Result<[u8; 4], VMError> {
        let Some(slice) = bytes.get(*ip..*ip + 4) else {
            return Err(VMError::UnexpectedEndOfBytecode(*ip));
        };

        *ip += 4;
        Ok(slice.try_into()?)
    }

    fn read_u32(&self, ip: &mut usize, bytes: &[u8]) -> Result<u32, VMError> {
        Ok(u32::from_le_bytes(self.fetch_4_bytes(ip, bytes)?))
    }

    fn read_i32(&self, ip: &mut usize, bytes: &[u8]) -> Result<i32, VMError> {
        Ok(i32::from_le_bytes(self.fetch_4_bytes(ip, bytes)?))
    }

    fn read_u8(&self, ip: &mut usize, bytes: &[u8]) -> Result<u8, VMError> {
        let Some(slice) = bytes.get(*ip + 1) else {
            return Err(VMError::UnexpectedEndOfBytecode(*ip));
        };

        *ip += 1;
        Ok(*slice)
    }

    fn pop_i32(&self, stack: &mut Vec<Value>) -> Result<i32, VMError> {
        match stack.pop().ok_or(VMError::StackUnderflow)? {
            Value::I32(i) => Ok(i),
            invalid => Err(VMError::InvalidOperandType(invalid.kind(), Type::I32)),
        }
    }

    fn pop_bool(&self, stack: &mut Vec<Value>) -> Result<bool, VMError> {
        match stack.pop().ok_or(VMError::StackUnderflow)? {
            Value::Bool(b) => Ok(b),
            invalid => Err(VMError::InvalidOperandType(invalid.kind(), Type::Bool)),
        }
    }

    fn get_chunk(&self, func_id: u32, module_id: u32) -> Result<&Chunk, VMError> {
        Ok(&self
            .modules
            .get(module_id as usize)
            .ok_or_else(|| VMError::InvalidModuleId(module_id))?
            .functions
            .get(func_id as usize)
            .ok_or_else(|| VMError::InvalidFunctionId(func_id))?
            .chunk)
    }
}
