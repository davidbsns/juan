use juan_bytecode::{
    Chunk, CompiledFunction, CompiledModule, Instruction::*, JumpKind, Opcode,
    error::InstructionError,
};
use juan_types::{FunctionId, FunctionSignature, IntType, TypeId, TypeKind};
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
            return_type: TypeId::new(0),
        },
    }
}

fn constant(value: i32) -> CompiledFunction {
    function("main", 0, |c| {
        c.emit(PushI32 { value });
        c.emit(Return {});
    })
}

fn module(name: &str, functions: Vec<CompiledFunction>) -> CompiledModule {
    let functions: index_vec::IndexVec<FunctionId, _> = functions.into_iter().collect();
    let lookup = functions
        .iter_enumerated()
        .map(|(id, f)| (f.name.clone(), id))
        .collect();
    CompiledModule {
        name: name.into(),
        functions,
        types: index_vec::index_vec![TypeKind::Int(IntType::I32)],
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
fn nested_calls_resolve_function_ids_in_the_callers_module() {
    let mut vm = VM::new();
    for (name, value) in [("first", 11), ("second", 22)] {
        let entry = function("entry", 0, |c| {
            c.emit(Call {
                function: 1,
                arguments: 0,
            });
            c.emit(Return {});
        });
        vm.load(module(name, vec![entry, constant(value)])).unwrap();
    }

    assert_eq!(vm.call("second.entry".into()).unwrap(), Value::I32(22));
    assert_eq!(vm.call("first.entry".into()).unwrap(), Value::I32(11));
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
    m.lookup.insert("old".into(), FunctionId::new(42));
    let mut vm = VM::new();
    vm.load(m).unwrap();
    assert!(matches!(vm.call("math.old".into()),
        Err(VMError::FunctionNotFound { module, name }) if module == "math" && name == "old"));
}

#[test]
fn a_trap_inside_a_call_does_not_poison_the_next_call() {
    let mut vm = VM::new();
    let outer = function("outer", 1, |c| {
        c.emit(Call {
            function: 1,
            arguments: 0,
        });
        c.emit(Return {});
    });
    let inner = function("inner", 0, |c| {
        for n in [1, 0] {
            c.emit(PushI32 { value: n });
        }
        c.emit(Div {});
        c.emit(Return {});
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
    main.signature.parameter_types = vec![TypeId::new(0)];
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
                c.emit(PushI32 { value: 42 });
            }
            c.emit(Call {
                function: 1,
                arguments: count,
            });
            c.emit(Return {});
        });
        let mut identity = function("identity", 1, |c| {
            c.emit(LoadLocal { slot: 0 });
            c.emit(Return {});
        });
        identity.signature.parameter_types = vec![TypeId::new(0)];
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
        let offset = c.emit_jump(JumpKind::Always);
        c.patch_jump(offset, c.bytes().len() as u32);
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
            c.emit(Jump { target: address });
        });
        assert!(
            matches!(result, Err(VMError::InvalidJumpTarget { target, len: 5 }) if target == address as usize),
            "address {address}: {result:?}"
        );
    }
}

#[test]
fn conditional_jumps_validate_only_taken_targets() {
    for (op, taken_when) in [
        (JumpIfTrue { target: 99 }, true),
        (JumpIfFalse { target: 99 }, false),
    ] {
        for condition in [true, false] {
            let result = run(|c| {
                c.emit(PushBool {
                    value: condition as u8,
                });
                c.emit(op);
                c.emit(PushI32 { value: 42 });
                c.emit(Return {});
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
        (JumpKind::IfTrue, true, 10),
        (JumpKind::IfTrue, false, 11),
        (JumpKind::IfFalse, true, 11),
        (JumpKind::IfFalse, false, 10),
    ] {
        let result = run(|c| {
            c.emit(PushI32 { value: 10 });
            c.emit(PushBool {
                value: condition as u8,
            });
            let skip = c.emit_jump(op);
            c.emit(PushI32 { value: 1 });
            c.emit(Add {});
            c.patch_jump(skip, c.bytes().len() as u32);
            c.emit(Return {});
        });
        assert_eq!(result.unwrap(), Value::I32(expected), "{op:?} {condition}");
    }
}

#[test]
fn jump_skips_unreachable_instructions() {
    let result = run(|c| {
        let skip = c.emit_jump(JumpKind::Always);
        c.emit(Pop {});
        c.patch_jump(skip, c.bytes().len() as u32);
        c.emit(PushI32 { value: -42 });
        c.emit(Return {});
    });
    assert_eq!(result.unwrap(), Value::I32(-42));
}

// Only malformed streams bypass emit. Postcard stores Chunk as (bytes, generation).
fn run_raw(bytes: &[u8]) -> Result<Value, VMError> {
    let mut encoded = Vec::new();
    postcard::to_extend(&(bytes, 1u32), &mut encoded).unwrap();
    run(|chunk| *chunk = postcard::from_bytes(&encoded).unwrap())
}

#[test]
fn unknown_opcode_reports_the_byte() {
    assert!(matches!(
        run_raw(&[Opcode::PushUnit as u8, 0xff]),
        Err(VMError::Instruction {
            offset: 1,
            source: InstructionError::InvalidOpcode(0xff),
        })
    ));
}

#[test]
fn missing_return_reports_the_end_offset() {
    assert!(matches!(
        run(|_| {}),
        Err(VMError::Instruction {
            offset: 0,
            source: InstructionError::UnexpectedEnd,
        })
    ));
    assert!(matches!(
        run(|c| c.emit(PushUnit {})),
        Err(VMError::Instruction {
            offset: 1,
            source: InstructionError::UnexpectedEnd,
        })
    ));
}

#[test]
fn truncated_operands_report_the_start_of_the_instruction() {
    for op in [
        Opcode::PushBool,
        Opcode::PushI8,
        Opcode::PushI16,
        Opcode::PushI32,
        Opcode::PushI64,
        Opcode::PushU8,
        Opcode::PushU16,
        Opcode::PushU32,
        Opcode::PushU64,
        Opcode::LoadLocal,
        Opcode::StoreLocal,
        Opcode::Jump,
        Opcode::JumpIfTrue,
        Opcode::JumpIfFalse,
        Opcode::Call,
    ] {
        let mut bytes = vec![Opcode::PushUnit as u8, op as u8];
        for available in 0..op.size() - 1 {
            let result = run_raw(&bytes);
            bytes.push(0);
            assert!(
                matches!(
                    result,
                    Err(VMError::Instruction {
                        offset: 1,
                        source: InstructionError::UnexpectedEnd,
                    })
                ),
                "{op:?} with {available} operand bytes: {result:?}"
            );
        }
    }
}

#[test]
fn empty_stack_cannot_supply_an_operand_or_return_value() {
    for op in [
        Pop {},
        Return {},
        Neg {},
        Not {},
        StoreLocal { slot: 10 },
        JumpIfTrue { target: 10 },
        JumpIfFalse { target: 10 },
    ] {
        let result = run(|c| c.emit(op));
        assert!(
            matches!(result, Err(VMError::StackUnderflow)),
            "{op:?}: {result:?}"
        );
    }
}

#[test]
fn binary_operations_require_a_left_operand() {
    for op in [
        Add {},
        Sub {},
        Mul {},
        Div {},
        Rem {},
        Eq {},
        Ne {},
        Ge {},
        Gt {},
        Le {},
        Lt {},
    ] {
        let result = run(|c| {
            c.emit(PushI32 { value: 1 });
            c.emit(op);
        });
        assert!(
            matches!(result, Err(VMError::StackUnderflow)),
            "{op:?}: {result:?}"
        );
    }
}

#[test]
fn invalid_local_reads_and_writes_report_the_slot() {
    for op in [LoadLocal { slot: 3 }, StoreLocal { slot: 3 }] {
        let result = run(|c| {
            if matches!(op, StoreLocal { .. }) {
                c.emit(PushUnit {});
            }
            c.emit(op);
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
            c.emit(Call {
                function: id,
                arguments: count,
            });
        })
    };
    assert!(matches!(call(0, 1), Err(VMError::StackUnderflow)));
    assert!(
        matches!(call(42, 0), Err(VMError::InvalidFunctionId(id)) if id == FunctionId::new(42))
    );
}

#[test]
fn negation_rejects_booleans() {
    let result = run(|c| {
        c.emit(PushBool { value: 1 });
        c.emit(Neg {});
    });
    assert!(matches!(
        result,
        Err(VMError::InvalidNegation(TypeKind::Bool))
    ));
}

#[test]
fn numeric_binary_operations_reject_mixed_operands() {
    for op in [
        Add {},
        Sub {},
        Mul {},
        Div {},
        Rem {},
        Ge {},
        Gt {},
        Le {},
        Lt {},
    ] {
        let result = run(|c| {
            c.emit(PushBool { value: 1 });
            c.emit(PushI32 { value: 1 });
            c.emit(op);
        });
        assert!(
            matches!(
                result,
                Err(VMError::InvalidOperandType {
                    expected: TypeKind::Bool,
                    got: TypeKind::Int(IntType::I32)
                })
            ),
            "{op:?}: {result:?}"
        );
    }
}

#[test]
fn boolean_operations_reject_unit() {
    for op in [Not {}, JumpIfTrue { target: 6 }, JumpIfFalse { target: 6 }] {
        let result = run(|c| {
            c.emit(PushUnit {});
            c.emit(op);
        });
        assert!(
            matches!(
                result,
                Err(VMError::InvalidOperandType {
                    expected: TypeKind::Bool,
                    got: TypeKind::Unit
                })
            ),
            "{op:?}: {result:?}"
        );
    }
}

#[test]
fn equality_rejects_mixed_types() {
    for op in [Eq {}, Ne {}] {
        let result = run(|c| {
            c.emit(PushI32 { value: 1 });
            c.emit(PushBool { value: 1 });
            c.emit(op);
        });
        assert!(
            matches!(
                result,
                Err(VMError::InvalidOperandType {
                    expected: TypeKind::Bool,
                    got: TypeKind::Int(IntType::I32)
                })
            ),
            "{op:?}: {result:?}"
        );
    }
}
