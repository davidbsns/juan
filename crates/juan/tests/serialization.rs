use std::sync::LazyLock;

use juan_bytecode::{CompiledModule, error::DecodeError};
use juan_lang::{VM, Value, compile};
use juan_types::{FunctionId, IntType, TypeKind};

const SOURCE: &str = "module example
    fn main(): i32 => choose(3, false)
    fn choose(n: i32, positive: bool): i32 {
        let squared: i32 = n * n
        if positive { squared } else { -squared }
    }
    fn flag(): bool => true
    fn empty() {}";

// Reuse immutable bytes while decoding a fresh module for each test.
static EXAMPLE: LazyLock<Vec<u8>> = LazyLock::new(|| compile(SOURCE).unwrap().to_bytes().unwrap());

fn round_trip(source: &str) -> CompiledModule {
    let bytes = compile(source).unwrap().to_bytes().unwrap();
    CompiledModule::from_bytes(&bytes).unwrap()
}

#[test]
fn decoded_wide_constants_keep_their_high_bits_and_signedness() {
    let module = round_trip(
        "module test
        fn minimum(): i64 => -9223372036854775808
        fn maximum(): u64 => 18446744073709551615
        fn ordered(): bool => maximum() > 9223372036854775807",
    );
    let mut vm = VM::new();
    vm.load(module).unwrap();
    assert_eq!(
        vm.call("test.minimum".into()).unwrap(),
        Value::I64(i64::MIN)
    );
    assert_eq!(
        vm.call("test.maximum".into()).unwrap(),
        Value::U64(u64::MAX)
    );
    assert_eq!(vm.call("test.ordered".into()).unwrap(), Value::Bool(true));
}

#[test]
fn decoded_functions_keep_their_order_names_slots_and_instructions() {
    let original = compile(SOURCE).unwrap();
    let decoded = CompiledModule::from_bytes(&original.to_bytes().unwrap()).unwrap();
    assert_eq!(decoded.name, original.name);
    assert_eq!(decoded.lookup, original.lookup);
    assert_eq!(decoded.functions.len(), original.functions.len());
    for (before, after) in original.functions.iter().zip(&decoded.functions) {
        assert_eq!(after.name, before.name);
        assert_eq!(after.local_count, before.local_count);
        assert_eq!(after.chunk.bytes(), before.chunk.bytes());
    }
}

#[test]
fn decoded_signatures_preserve_parameter_order_and_return_types() {
    let module = CompiledModule::from_bytes(&EXAMPLE).unwrap();
    let signature = &module.functions[module.lookup["choose"]].signature;
    let kind = |id: &juan_types::TypeId| module.types[*id];
    assert!(
        signature
            .parameter_types
            .iter()
            .map(kind)
            .eq([TypeKind::Int(IntType::I32), TypeKind::Bool])
    );
    assert_eq!(kind(&signature.return_type), TypeKind::Int(IntType::I32));
    let flag = &module.functions[module.lookup["flag"]].signature;
    assert!(flag.parameter_types.is_empty());
    assert_eq!(kind(&flag.return_type), TypeKind::Bool);
    let empty = &module.functions[module.lookup["empty"]].signature;
    assert_eq!(kind(&empty.return_type), TypeKind::Unit);
}

#[test]
fn decoded_recursive_function_preserves_shadowing_and_nested_branches() {
    let source = "module series
        fn sum(n: i32): i32 {
            let done = n <= 0
            if done { 0 } else {
                let previous = {
                    let n = n - 1
                    ((sum))(n)
                }
                if n == 1 { 1 } else { previous + n }
            }
        }
        fn zero(): i32 => sum(0)
        fn one(): i32 => sum(1)
        fn many(): i32 => sum(10)";
    for module in [compile(source).unwrap(), round_trip(source)] {
        let mut vm = VM::new();
        vm.load(module).unwrap();
        for (name, expected) in [("many", 55), ("zero", 0), ("one", 1)] {
            assert_eq!(
                vm.call(format!("series.{name}")).unwrap(),
                Value::I32(expected)
            );
        }
    }
}

#[test]
fn decoded_module_runs_by_name_in_a_fresh_vm() {
    let mut vm = VM::new();
    vm.load(CompiledModule::from_bytes(&EXAMPLE).unwrap())
        .unwrap();
    for (name, expected) in [
        ("main", Value::I32(-9)),
        ("flag", Value::Bool(true)),
        ("empty", Value::Unit),
    ] {
        assert_eq!(vm.call(format!("example.{name}")).unwrap(), expected);
    }
}

#[test]
fn decoded_recursive_calls_use_their_own_modules_ids() {
    let mut vm = VM::new();
    vm.load(round_trip("module other\nfn main(): i32 => 99"))
        .unwrap();
    vm.load(round_trip(
        "module game.math
        fn sum(n: i32): i32 => if n == 0 { 0 } else { n + sum(n - 1) }
        fn main(): i32 => sum(6)",
    ))
    .unwrap();
    assert_eq!(vm.call("game.math.main".into()).unwrap(), Value::I32(21));
    assert_eq!(vm.call("other.main".into()).unwrap(), Value::I32(99));
}

#[test]
fn repeated_round_trips_produce_stable_bytes() {
    let bytes = EXAMPLE.as_slice();
    let decoded = CompiledModule::from_bytes(bytes).unwrap();
    assert_eq!(decoded.to_bytes().unwrap(), bytes);
}

#[test]
fn bad_magic_rejects_an_otherwise_valid_module() {
    let mut bytes = EXAMPLE.to_vec();
    bytes[0] ^= 1;
    assert!(matches!(
        CompiledModule::from_bytes(&bytes),
        Err(DecodeError::InvalidHeader)
    ));
}

#[test]
fn unsupported_format_reports_the_encoded_version() {
    let mut bytes = EXAMPLE.to_vec();
    let start = b"JUAN".len();
    bytes[start..start + 2].copy_from_slice(&0x1234u16.to_le_bytes());
    assert!(matches!(
        CompiledModule::from_bytes(&bytes),
        Err(DecodeError::UnsupportedVersion(0x1234))
    ));
}

#[test]
fn every_truncated_prefix_of_a_real_module_is_rejected() {
    let bytes = EXAMPLE.as_slice();
    let header_len = b"JUAN".len() + size_of::<u16>();
    for end in 0..bytes.len() {
        match CompiledModule::from_bytes(&bytes[..end]) {
            Err(DecodeError::InvalidHeader) if end < header_len => (),
            Err(DecodeError::Postcard(_)) if end >= header_len => (),
            other => panic!("unexpected result for {end} bytes: {other:?}"),
        }
    }
}

#[test]
fn empty_module_round_trips_without_inventing_an_entry_point() {
    let module = round_trip("module empty");
    assert_eq!(module.name, "empty");
    assert!(module.functions.is_empty());
    assert!(module.lookup.is_empty());
}

#[test]
fn function_zero_remains_callable_after_decoding() {
    let module = round_trip("module test\nfn only(): i32 => 0");
    assert_eq!(module.lookup.get("only"), Some(&FunctionId::new(0)));
    let mut vm = VM::new();
    vm.load(module).unwrap();
    assert_eq!(vm.call("test.only".into()).unwrap(), Value::I32(0));
}
