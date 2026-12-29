use juan_bytecode::{Chunk, CompiledFunction, CompiledModule, Opcode::*};
use juan_sema::types::{FunctionSignature, Type};
use juan_vm::{VM, error::VMError, value::Value};

fn function(name: &str, local_count: u32, emit: impl FnOnce(&mut Chunk)) -> CompiledFunction {
    let mut chunk = Chunk::new();
    emit(&mut chunk);
    CompiledFunction {
        name: name.into(),
        local_count,
        chunk,
        signature: FunctionSignature {
            parameter_types: vec![],
            return_type: Type::I32,
        },
    }
}

fn constant(value: i32) -> CompiledFunction {
    function("main", 0, |c| {
        c.write_opcode(PushInt);
        c.write_i32(value);
        c.write_opcode(Return);
    })
}

fn module(name: &str, functions: Vec<CompiledFunction>) -> CompiledModule {
    let lookup = functions
        .iter()
        .enumerate()
        .map(|(id, f)| (f.name.clone(), id as u32))
        .collect();
    CompiledModule {
        name: name.into(),
        functions,
        lookup,
    }
}

fn run(emit: impl FnOnce(&mut Chunk)) -> Result<Value, VMError> {
    let mut vm = VM::new();
    vm.load(module("test", vec![function("main", 0, emit)]))?;
    vm.call("test.main".into())
}

#[test]
fn duplicate_load_preserves_the_original_module() {
    let mut vm = VM::new();
    vm.load(module("math", vec![constant(7)])).unwrap();
    assert!(matches!(vm.load(module("math", vec![constant(99)])),
        Err(VMError::ModuleAlreadyLoaded(name)) if name == "math"));
    assert_eq!(vm.call("math.main".into()).unwrap(), Value::I32(7));
}

#[test]
fn last_dot_separates_the_function_from_its_module() {
    let mut vm = VM::new();
    vm.load(module("game", vec![constant(1)])).unwrap();
    vm.load(module("game.math", vec![constant(2)])).unwrap();
    assert_eq!(vm.call("game.math.main".into()).unwrap(), Value::I32(2));
    assert_eq!(vm.call("game.main".into()).unwrap(), Value::I32(1));
}

#[test]
fn lookup_errors_identify_the_missing_path_component() {
    let mut vm = VM::new();
    vm.load(module("math", vec![])).unwrap();
    assert!(matches!(vm.call("main".into()),
        Err(VMError::InvalidFunctionPath(path)) if path == "main"));
    assert!(matches!(vm.call("other.main".into()),
        Err(VMError::ModuleNotFound(name)) if name == "other"));
    assert!(matches!(vm.call("math.main".into()),
        Err(VMError::FunctionNotFound {module, name}) if module == "math" && name == "main"));
}

#[test]
fn stale_lookup_entry_returns_an_error() {
    let mut m = module("math", vec![]);
    m.lookup.insert("old".into(), 42);
    let mut vm = VM::new();
    vm.load(m).unwrap();
    assert!(matches!(vm.call("math.old".into()),
        Err(VMError::FunctionNotFound { module, name }) if module == "math" && name == "old"));
}

#[test]
fn a_trap_inside_a_call_does_not_poison_the_next_call() {
    let mut vm = VM::new();
    let outer = function("outer", 1, |c| {
        c.write_opcode(Call);
        c.write_u32(1);
        c.write_u32(0);
        c.write_opcode(Return);
    });
    let inner = function("inner", 0, |c| {
        for n in [1, 0] {
            c.write_opcode(PushInt);
            c.write_i32(n);
        }
        c.write_opcode(Div);
        c.write_opcode(Return);
    });
    vm.load(module("test", vec![outer, inner, constant(42)]))
        .unwrap();
    assert!(matches!(
        vm.call("test.outer".into()),
        Err(VMError::DivisionByZero)
    ));
    assert_eq!(vm.call("test.main".into()).unwrap(), Value::I32(42));
}

#[test]
fn entry_point_requires_zero_parameters() {
    let mut main = constant(42);
    main.signature.parameter_types = vec![Type::I32];
    main.local_count = 1;
    let mut vm = VM::new();
    vm.load(module("test", vec![main])).unwrap();
    assert!(matches!(
        vm.call("test.main".into()),
        Err(VMError::ArityMismatch {
            expected: 1,
            got: 0
        })
    ));
}

#[test]
fn nested_calls_reject_too_few_or_too_many_arguments() {
    for count in [0, 2] {
        let main = function("main", 0, |c| {
            for _ in 0..count {
                c.write_opcode(PushInt);
                c.write_i32(42);
            }
            c.write_opcode(Call);
            c.write_u32(1);
            c.write_u32(count);
            c.write_opcode(Return);
        });
        let mut identity = function("identity", 1, |c| {
            c.write_opcode(LoadLocal);
            c.write_u32(0);
            c.write_opcode(Return);
        });
        identity.signature.parameter_types = vec![Type::I32];
        let mut vm = VM::new();
        vm.load(module("test", vec![main, identity])).unwrap();
        let result = vm.call("test.main".into());
        assert!(
            matches!(result, Err(VMError::ArityMismatch { expected: 1, got }) if got == count),
            "{count} arguments: {result:?}"
        );
    }
}

#[test]
fn jump_to_the_end_of_the_chunk_is_invalid() {
    let result = run(|c| {
        let offset = c.emit_jump(Jump);
        c.patch_jump(offset);
    });
    assert!(matches!(
        result,
        Err(VMError::InvalidJumpTarget { target: 5, len: 5 })
    ));
}

#[test]
fn jumps_beyond_the_chunk_report_the_target_and_length() {
    for address in [6, u32::MAX] {
        let result = run(|c| {
            c.write_opcode(Jump);
            c.write_u32(address);
        });
        assert!(
            matches!(result, Err(VMError::InvalidJumpTarget { target, len: 5 }) if target == address as usize),
            "address {address}: {result:?}"
        );
    }
}

#[test]
fn conditional_jumps_validate_only_taken_targets() {
    for (op, taken_when) in [(JumpIfTrue, true), (JumpIfFalse, false)] {
        for condition in [true, false] {
            let result = run(|c| {
                c.write_opcode(PushBool);
                c.write_u8(condition as u8);
                c.write_opcode(op);
                c.write_u32(99);
                c.write_opcode(PushInt);
                c.write_i32(42);
                c.write_opcode(Return);
            });
            if condition == taken_when {
                assert!(
                    matches!(
                        result,
                        Err(VMError::InvalidJumpTarget {
                            target: 99,
                            len: 13
                        })
                    ),
                    "{op:?} {condition}: {result:?}"
                );
            } else {
                assert_eq!(result.unwrap(), Value::I32(42), "{op:?} {condition}");
            }
        }
    }
}

#[test]
fn conditional_jumps_consume_the_condition_on_both_paths() {
    for (op, condition, expected) in [
        (JumpIfTrue, true, 10),
        (JumpIfTrue, false, 11),
        (JumpIfFalse, true, 11),
        (JumpIfFalse, false, 10),
    ] {
        let result = run(|c| {
            c.write_opcode(PushInt);
            c.write_i32(10);
            c.write_opcode(PushBool);
            c.write_u8(condition as u8);
            let skip = c.emit_jump(op);
            c.write_opcode(PushInt);
            c.write_i32(1);
            c.write_opcode(Add);
            c.patch_jump(skip);
            c.write_opcode(Return);
        });
        assert_eq!(result.unwrap(), Value::I32(expected), "{op:?} {condition}");
    }
}

#[test]
fn jump_skips_unreachable_instructions() {
    let result = run(|c| {
        let skip = c.emit_jump(Jump);
        c.write_opcode(Pop);
        c.patch_jump(skip);
        c.write_opcode(PushInt);
        c.write_i32(-42);
        c.write_opcode(Return);
    });
    assert_eq!(result.unwrap(), Value::I32(-42));
}

#[test]
fn unknown_opcode_reports_the_byte() {
    assert!(matches!(run(|c| c.write_u8(0xff)),
        Err(VMError::TryFromPrimitiveOpcode(e)) if e.number == 0xff));
}

#[test]
fn missing_return_reports_the_end_offset() {
    assert!(matches!(
        run(|_| {}),
        Err(VMError::UnexpectedEndOfBytecode(0))
    ));
    assert!(matches!(
        run(|c| c.write_opcode(PushUnit)),
        Err(VMError::UnexpectedEndOfBytecode(1))
    ));
}

#[test]
fn truncated_operands_report_the_start_of_the_incomplete_read() {
    for (op, width) in [
        (PushBool, 1),
        (PushInt, 4),
        (LoadLocal, 4),
        (StoreLocal, 4),
        (Jump, 4),
        (JumpIfTrue, 4),
        (JumpIfFalse, 4),
        (Call, 8),
    ] {
        for available in 0..width {
            let result = run(|c| {
                c.write_opcode(op);
                for _ in 0..available {
                    c.write_u8(0);
                }
            });
            let expected = if available >= 4 { 5 } else { 1 };
            assert!(
                matches!(result, Err(VMError::UnexpectedEndOfBytecode(ip)) if ip == expected),
                "{op:?} with {available} operand bytes: {result:?}"
            );
        }
    }
}

#[test]
fn empty_stack_cannot_supply_an_operand_or_return_value() {
    for op in [Pop, Return, Neg, Not, StoreLocal, JumpIfTrue, JumpIfFalse] {
        let result = run(|c| {
            c.write_opcode(op);
            if matches!(op, StoreLocal | JumpIfTrue | JumpIfFalse) {
                c.write_u32(10);
            }
        });
        assert!(
            matches!(result, Err(VMError::StackUnderflow)),
            "{op:?}: {result:?}"
        );
    }
}

#[test]
fn binary_operations_require_a_left_operand() {
    for op in [Add, Sub, Mul, Div, Rem, Eq, Ne, Ge, Gt, Le, Lt] {
        let result = run(|c| {
            c.write_opcode(PushInt);
            c.write_i32(1);
            c.write_opcode(op);
        });
        assert!(
            matches!(result, Err(VMError::StackUnderflow)),
            "{op:?}: {result:?}"
        );
    }
}

#[test]
fn invalid_local_reads_and_writes_report_the_slot() {
    for op in [LoadLocal, StoreLocal] {
        let result = run(|c| {
            if op == StoreLocal {
                c.write_opcode(PushUnit);
            }
            c.write_opcode(op);
            c.write_u32(3);
        });
        assert!(
            matches!(result, Err(VMError::InvalidSlot(3))),
            "{op:?}: {result:?}"
        );
    }
}

#[test]
fn calls_reject_missing_arguments_and_invalid_function_ids() {
    let call = |id, count| {
        run(|c| {
            c.write_opcode(Call);
            c.write_u32(id);
            c.write_u32(count);
        })
    };
    assert!(matches!(call(0, 1), Err(VMError::StackUnderflow)));
    assert!(matches!(call(42, 0), Err(VMError::InvalidFunctionId(42))));
}

#[test]
fn integer_operations_reject_boolean_operands() {
    for op in [Neg, Add, Sub, Mul, Div, Rem, Ge, Gt, Le, Lt] {
        let result = run(|c| {
            c.write_opcode(PushBool);
            c.write_u8(1);
            if op != Neg {
                c.write_opcode(PushInt);
                c.write_i32(1);
            }
            c.write_opcode(op);
        });
        assert!(
            matches!(
                result,
                Err(VMError::InvalidOperandType {
                    expected: Type::I32,
                    got: Type::Bool
                })
            ),
            "{op:?}: {result:?}"
        );
    }
}

#[test]
fn boolean_operations_reject_unit() {
    for op in [Not, JumpIfTrue, JumpIfFalse] {
        let result = run(|c| {
            c.write_opcode(PushUnit);
            c.write_opcode(op);
            if op != Not {
                c.write_u32(6);
            }
        });
        assert!(
            matches!(
                result,
                Err(VMError::InvalidOperandType {
                    expected: Type::Bool,
                    got: Type::Unit
                })
            ),
            "{op:?}: {result:?}"
        );
    }
}

#[test]
fn equality_rejects_mixed_types() {
    for op in [Eq, Ne] {
        let result = run(|c| {
            c.write_opcode(PushInt);
            c.write_i32(1);
            c.write_opcode(PushBool);
            c.write_u8(1);
            c.write_opcode(op);
        });
        assert!(
            matches!(
                result,
                Err(VMError::InvalidOperandType {
                    expected: Type::Bool,
                    got: Type::I32
                })
            ),
            "{op:?}: {result:?}"
        );
    }
}
