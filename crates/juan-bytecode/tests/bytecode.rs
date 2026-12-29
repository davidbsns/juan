use juan_bytecode::{Chunk, CompiledFunction, CompiledModule, Opcode, error::DecodeError};
use juan_sema::types::{FunctionSignature, Type};

#[test]
fn opcodes_occupy_one_byte_and_decode_to_the_original_instruction() {
    use Opcode::*;
    let ops = [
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
    ];
    let mut chunk = Chunk::new();
    for op in ops {
        chunk.write_opcode(op);
    }
    assert_eq!(chunk.bytes().len(), ops.len());
    for (&byte, expected) in chunk.bytes().iter().zip(ops) {
        assert_eq!(Opcode::try_from(byte).unwrap(), expected);
    }
}

#[test]
fn invalid_opcode_preserves_the_offending_byte() {
    let err = Opcode::try_from(0xff).unwrap_err();
    assert_eq!(err.number, 0xff);
}

#[test]
fn signed_operands_use_four_little_endian_bytes() {
    for (value, bytes) in [
        (i32::MIN, [0, 0, 0, 0x80]),
        (-2, [0xfe, 0xff, 0xff, 0xff]),
        (0, [0; 4]),
        (0x1234_5678, [0x78, 0x56, 0x34, 0x12]),
        (i32::MAX, [0xff, 0xff, 0xff, 0x7f]),
    ] {
        let mut chunk = Chunk::new();
        chunk.write_i32(value);
        assert_eq!(chunk.bytes(), bytes, "{value}");
    }
}

#[test]
fn unsigned_operands_keep_the_high_bit_and_byte_order() {
    let mut chunk = Chunk::new();
    chunk.write_u32(0xfedc_ba98);
    chunk.write_u32(u32::MAX);
    assert_eq!(
        chunk.bytes(),
        [0x98, 0xba, 0xdc, 0xfe, 0xff, 0xff, 0xff, 0xff]
    );
}

#[test]
fn byte_operands_round_trip_every_bit_pattern() {
    let mut chunk = Chunk::new();
    for byte in 0..=u8::MAX {
        chunk.write_u8(byte);
    }
    assert!(chunk.bytes().iter().copied().eq(0..=u8::MAX));
}

#[test]
fn mixed_width_instructions_have_no_padding() {
    let mut chunk = Chunk::new();
    chunk.write_opcode(Opcode::PushBool);
    chunk.write_u8(0);
    chunk.write_opcode(Opcode::Call);
    chunk.write_u32(256);
    chunk.write_u32(1);
    chunk.write_opcode(Opcode::Return);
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
fn jump_placeholder_starts_immediately_after_the_opcode() {
    for op in [Opcode::Jump, Opcode::JumpIfFalse, Opcode::JumpIfTrue] {
        let mut chunk = Chunk::new();
        let offset = chunk.emit_jump(op);
        assert_eq!(offset, 1);
        assert_eq!(chunk.bytes(), [op as u8, 0, 0, 0, 0]);
        chunk.patch_jump(offset);
        assert_eq!(chunk.bytes(), [op as u8, 5, 0, 0, 0]);
    }
}

#[test]
fn patching_one_branch_preserves_other_targets_and_instructions() {
    let mut chunk = Chunk::new();
    chunk.write_opcode(Opcode::PushBool);
    chunk.write_u8(1);
    let otherwise = chunk.emit_jump(Opcode::JumpIfFalse);
    chunk.write_opcode(Opcode::PushUnit);
    let end = chunk.emit_jump(Opcode::Jump);
    chunk.patch_jump(otherwise);
    assert_eq!(&chunk.bytes()[end..end + 4], &[0; 4]);
    chunk.write_opcode(Opcode::PushUnit);
    chunk.patch_jump(end);
    chunk.write_opcode(Opcode::Return);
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
    let outer = chunk.emit_jump(Opcode::JumpIfFalse);
    let inner = chunk.emit_jump(Opcode::JumpIfTrue);
    for _ in 10..255 {
        chunk.write_opcode(Opcode::PushUnit);
    }
    chunk.patch_jump(inner);
    chunk.write_opcode(Opcode::Pop);
    chunk.patch_jump(outer);
    assert_eq!(&chunk.bytes()[inner..inner + 4], &[255, 0, 0, 0]);
    assert_eq!(&chunk.bytes()[outer..outer + 4], &[0, 1, 0, 0]);
}

fn module(names: &[&str]) -> CompiledModule {
    let functions = names
        .iter()
        .map(|name| {
            let mut chunk = Chunk::new();
            chunk.write_opcode(Opcode::PushUnit);
            chunk.write_opcode(Opcode::Return);
            CompiledFunction {
                name: (*name).into(),
                signature: FunctionSignature {
                    parameter_types: vec![],
                    return_type: Type::Unit,
                },
                local_count: 0,
                chunk,
            }
        })
        .collect();
    CompiledModule {
        name: "m".into(),
        functions,
        lookup: Default::default(),
    }
}

#[test]
fn version_one_header_precedes_the_postcard_payload() {
    let bytes = module(&[]).to_bytes().unwrap();
    assert_eq!(&bytes[..6], b"JUAN\x01\x00");
    let payload: CompiledModule = postcard::from_bytes(&bytes[6..]).unwrap();
    assert_eq!(payload.name, "m");
    assert!(payload.functions.is_empty());
}

#[test]
fn stale_lookup_is_omitted_and_rebuilt_in_declaration_order() {
    let mut original = module(&["z", "a"]);
    let bytes = original.to_bytes().unwrap();
    original.lookup.insert("removed".into(), 0);
    original.lookup.insert("a".into(), 37);
    assert_eq!(original.to_bytes().unwrap(), bytes);
    let decoded = CompiledModule::from_bytes(&bytes).unwrap();
    assert_eq!(decoded.lookup.len(), 2);
    assert_eq!(decoded.lookup["z"], 0);
    assert_eq!(decoded.lookup["a"], 1);
}

#[test]
fn serialization_preserves_patched_targets_and_multibyte_local_counts() {
    let mut original = module(&["test"]);
    let mut chunk = Chunk::new();
    let target = chunk.emit_jump(Opcode::Jump);
    chunk.write_opcode(Opcode::PushInt);
    chunk.write_i32(-1);
    chunk.patch_jump(target);
    chunk.write_opcode(Opcode::PushUnit);
    chunk.write_opcode(Opcode::Return);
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
        &b"JUAN\x01\x00\x01\xff\x00"[..], // Invalid UTF-8 in the module name.
        &b"JUAN\x01\x00\x80"[..],         // Incomplete length varint.
        &b"JUAN\x01\x00\x00\x01"[..],     // One declared function, none encoded.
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
