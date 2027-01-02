use juan_bytecode::{
    Chunk, CompiledFunction, CompiledModule, Instruction,
    Instruction::*,
    JumpKind, Opcode,
    error::{DecodeError, InstructionError},
};
use juan_types::{FunctionId, FunctionSignature, TypeId, TypeKind};

// Version 3 wire order. Keep independent of the generated opcode discriminants.
const INSTRUCTIONS: [Instruction; 31] = [
    PushI8 { value: i8::MIN },
    PushI16 { value: i16::MIN },
    PushI32 { value: -42 },
    PushI64 { value: i64::MIN },
    PushU8 { value: u8::MAX },
    PushU16 { value: u16::MAX },
    PushU32 { value: u32::MAX },
    PushU64 { value: u64::MAX },
    PushUnit {},
    PushBool { value: 1 },
    LoadLocal { slot: 256 },
    StoreLocal { slot: u32::MAX },
    Add {},
    Sub {},
    Mul {},
    Div {},
    Rem {},
    Neg {},
    Not {},
    Eq {},
    Ne {},
    Ge {},
    Gt {},
    Le {},
    Lt {},
    Pop {},
    Call {
        function: 42,
        arguments: 2,
    },
    Jump { target: 123 },
    JumpIfTrue { target: 456 },
    JumpIfFalse { target: 789 },
    Return {},
];

#[test]
fn opcode_numbers_and_encoded_sizes_match_the_wire_format() {
    assert_eq!(size_of::<Opcode>(), 1);
    let mut chunk = Chunk::new();
    for (index, instruction) in INSTRUCTIONS.into_iter().enumerate() {
        let start = chunk.bytes().len();
        chunk.emit(instruction);
        let op = instruction.opcode();
        assert_eq!(chunk.bytes()[start], index as u8, "{op:?}");
        assert_eq!(Opcode::try_from(index as u8).unwrap(), op);
        assert_eq!(chunk.bytes().len() - start, op.size(), "{op:?}");
        assert_eq!(op.name(), format!("{op:?}"));
    }
}

#[test]
fn decoding_consumes_exactly_one_instruction_at_a_time() {
    let mut bytes = Vec::new();
    for instruction in INSTRUCTIONS {
        instruction.encode(&mut bytes);
    }
    let mut remaining = bytes.as_slice();
    for expected in INSTRUCTIONS {
        let before = remaining.len();
        assert_eq!(Instruction::decode(&mut remaining).unwrap(), expected);
        assert_eq!(before - remaining.len(), expected.opcode().size());
    }
    assert!(remaining.is_empty());
}

#[test]
fn truncated_instructions_leave_the_input_untouched() {
    for instruction in INSTRUCTIONS {
        let mut bytes = Vec::new();
        instruction.encode(&mut bytes);
        for len in 0..bytes.len() {
            let mut input = &bytes[..len];
            assert!(
                matches!(
                    Instruction::decode(&mut input),
                    Err(InstructionError::UnexpectedEnd)
                ),
                "{instruction:?} at {len}"
            );
            assert_eq!(input, &bytes[..len]);
        }
    }
}

#[test]
fn invalid_opcode_preserves_the_offending_byte() {
    assert_eq!(Opcode::try_from(0xff).unwrap_err().number, 0xff);
    let mut input = &[0xff, 0][..];
    assert!(matches!(
        Instruction::decode(&mut input),
        Err(InstructionError::InvalidOpcode(0xff))
    ));
    assert_eq!(input, &[0xff, 0]);
}

#[test]
fn i32_operands_use_four_little_endian_bytes() {
    for (value, bytes) in [
        (i32::MIN, [0, 0, 0, 0x80]),
        (-2, [0xfe, 0xff, 0xff, 0xff]),
        (0, [0; 4]),
        (0x1234_5678, [0x78, 0x56, 0x34, 0x12]),
        (i32::MAX, [0xff, 0xff, 0xff, 0x7f]),
    ] {
        let mut chunk = Chunk::new();
        chunk.emit(PushI32 { value });
        assert_eq!(&chunk.bytes()[1..], bytes, "{value}");
    }
}

#[test]
fn unsigned_operands_keep_the_high_bit_and_byte_order() {
    let mut chunk = Chunk::new();
    chunk.emit(Call {
        function: 0xfedc_ba98,
        arguments: u32::MAX,
    });
    assert_eq!(
        &chunk.bytes()[1..],
        [0x98, 0xba, 0xdc, 0xfe, 0xff, 0xff, 0xff, 0xff]
    );
}

#[test]
fn byte_operands_round_trip_every_bit_pattern() {
    let mut chunk = Chunk::new();
    for byte in 0..=u8::MAX {
        chunk.emit(PushBool { value: byte });
    }
    let mut input = chunk.bytes();
    for value in 0..=u8::MAX {
        assert_eq!(Instruction::decode(&mut input).unwrap(), PushBool { value });
    }
    assert!(input.is_empty());
}

#[test]
fn mixed_width_instructions_have_no_padding() {
    let mut chunk = Chunk::new();
    chunk.emit(PushBool { value: 0 });
    chunk.emit(Call {
        function: 256,
        arguments: 1,
    });
    chunk.emit(Return {});
    assert_eq!(
        chunk.bytes(),
        [
            Opcode::PushBool as u8,
            0,
            Opcode::Call as u8,
            0,
            1,
            0,
            0,
            1,
            0,
            0,
            0,
            Opcode::Return as u8,
        ]
    );
}

#[test]
fn jumps_can_be_patched_backwards_after_layout() {
    let mut chunk = Chunk::new();
    chunk.emit(PushUnit {});
    let target = chunk.bytes().len() as u32;
    chunk.emit(Pop {});
    let offset = chunk.emit_jump(JumpKind::Always);
    chunk.emit(Return {});
    chunk.patch_jump(offset, target);
    let mut bytes = &chunk.bytes()[offset - 1..];
    assert_eq!(Instruction::decode(&mut bytes).unwrap(), Jump { target: 1 });
    assert_eq!(bytes, &[Opcode::Return as u8]);
}

#[test]
fn jump_placeholder_starts_immediately_after_the_opcode() {
    for (kind, op) in [
        (JumpKind::Always, Opcode::Jump),
        (JumpKind::IfFalse, Opcode::JumpIfFalse),
        (JumpKind::IfTrue, Opcode::JumpIfTrue),
    ] {
        let mut chunk = Chunk::new();
        let offset = chunk.emit_jump(kind);
        assert_eq!(offset, 1);
        assert_eq!(chunk.bytes(), [op as u8, 0, 0, 0, 0]);
        chunk.patch_jump(offset, chunk.bytes().len() as u32);
        assert_eq!(chunk.bytes(), [op as u8, 5, 0, 0, 0]);
    }
}

#[test]
fn patching_one_branch_preserves_other_targets_and_instructions() {
    let mut chunk = Chunk::new();
    chunk.emit(PushBool { value: 1 });
    let otherwise = chunk.emit_jump(JumpKind::IfFalse);
    chunk.emit(PushUnit {});
    let end = chunk.emit_jump(JumpKind::Always);
    chunk.patch_jump(otherwise, chunk.bytes().len() as u32);
    assert_eq!(&chunk.bytes()[end..end + 4], &[0; 4]);
    chunk.emit(PushUnit {});
    chunk.patch_jump(end, chunk.bytes().len() as u32);
    chunk.emit(Return {});
    assert_eq!(
        chunk.bytes(),
        [
            Opcode::PushBool as u8,
            1,
            Opcode::JumpIfFalse as u8,
            13,
            0,
            0,
            0,
            Opcode::PushUnit as u8,
            Opcode::Jump as u8,
            14,
            0,
            0,
            0,
            Opcode::PushUnit as u8,
            Opcode::Return as u8,
        ]
    );
}

#[test]
fn nested_jumps_can_be_patched_in_reverse_order_across_byte_boundary() {
    let mut chunk = Chunk::new();
    let outer = chunk.emit_jump(JumpKind::IfFalse);
    let inner = chunk.emit_jump(JumpKind::IfTrue);
    for _ in 10..255 {
        chunk.emit(PushUnit {});
    }
    chunk.patch_jump(inner, chunk.bytes().len() as u32);
    chunk.emit(Pop {});
    chunk.patch_jump(outer, chunk.bytes().len() as u32);
    assert_eq!(&chunk.bytes()[inner..inner + 4], &[255, 0, 0, 0]);
    assert_eq!(&chunk.bytes()[outer..outer + 4], &[0, 1, 0, 0]);
}

fn module(names: &[&str]) -> CompiledModule {
    let functions = names
        .iter()
        .map(|name| {
            let mut chunk = Chunk::new();
            chunk.emit(PushUnit {});
            chunk.emit(Return {});
            CompiledFunction {
                name: (*name).into(),
                signature: FunctionSignature {
                    parameter_types: vec![],
                    return_type: TypeId::new(0),
                },
                local_count: 0,
                chunk,
            }
        })
        .collect();
    CompiledModule {
        name: "m".into(),
        functions,
        types: index_vec::index_vec![TypeKind::Unit],
        lookup: Default::default(),
    }
}

#[test]
fn version_three_header_precedes_the_postcard_payload() {
    let bytes = module(&[]).to_bytes().unwrap();
    assert_eq!(&bytes[..6], b"JUAN\x03\x00");
    let payload: CompiledModule = postcard::from_bytes(&bytes[6..]).unwrap();
    assert_eq!(payload.name, "m");
    assert!(payload.functions.is_empty());
}

#[test]
fn stale_lookup_is_omitted_and_rebuilt_in_declaration_order() {
    let mut original = module(&["z", "a"]);
    let bytes = original.to_bytes().unwrap();
    original.lookup.insert("removed".into(), FunctionId::new(0));
    original.lookup.insert("a".into(), FunctionId::new(37));
    assert_eq!(original.to_bytes().unwrap(), bytes);
    let decoded = CompiledModule::from_bytes(&bytes).unwrap();
    assert_eq!(decoded.lookup.len(), 2);
    assert_eq!(decoded.lookup["z"], FunctionId::new(0));
    assert_eq!(decoded.lookup["a"], FunctionId::new(1));
}

#[test]
fn serialization_preserves_patched_targets_and_multibyte_local_counts() {
    let mut original = module(&["test"]);
    let mut chunk = Chunk::new();
    let target = chunk.emit_jump(JumpKind::Always);
    chunk.emit(PushI32 { value: -1 });
    chunk.patch_jump(target, chunk.bytes().len() as u32);
    chunk.emit(PushUnit {});
    chunk.emit(Return {});
    original.functions[0].chunk = chunk;
    for count in [0, 127, 128, 256, u32::MAX] {
        original.functions[0].local_count = count;
        let decoded = CompiledModule::from_bytes(&original.to_bytes().unwrap()).unwrap();
        assert_eq!(decoded.functions[0].local_count, count);
        assert_eq!(decoded.functions[0].chunk, original.functions[0].chunk);
    }
}

#[test]
fn wrong_version_is_rejected_before_reading_the_payload() {
    for (bytes, expected) in [
        (b"JUAN\x00\x00", 0),
        (b"JUAN\x01\x00", 1),
        (b"JUAN\x02\x00", 2),
        (b"JUAN\x00\x01", 256),
        (b"JUAN\xff\xff", u16::MAX),
    ] {
        assert!(matches!(CompiledModule::from_bytes(bytes),
            Err(DecodeError::UnsupportedVersion(version)) if version == expected));
    }
}

#[test]
fn malformed_payloads_are_distinct_from_header_errors() {
    for bytes in [
        &b"JUAN\x03\x00\x01\xff\x00"[..], // Invalid UTF-8 in the module name.
        &b"JUAN\x03\x00\x80"[..],         // Incomplete length varint.
        &b"JUAN\x03\x00\x00\x01"[..],     // One declared function, none encoded.
    ] {
        assert!(
            matches!(
                CompiledModule::from_bytes(bytes),
                Err(DecodeError::Postcard(_))
            ),
            "{bytes:?}"
        );
    }
}

#[test]
fn decoded_signatures_reject_unknown_type_ids() {
    let mut m = module(&["f"]);
    m.functions[0].signature.return_type = TypeId::new(1);
    assert!(matches!(
        CompiledModule::from_bytes(&m.to_bytes().unwrap()),
        Err(DecodeError::InvalidTypeId(id)) if id == TypeId::new(1)
    ));
}
