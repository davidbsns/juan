use std::collections::{HashMap, HashSet};

use juan_types::{FloatType, IntType, IntWidth, PrimitiveTypes, Signedness, TypeKind, TypeTable};

#[test]
fn registration_reuses_existing_ids_even_out_of_order() {
    let mut table = TypeTable::new();
    let unit = table.intern(TypeKind::Unit);
    let int = table.intern(TypeKind::Int(IntType::I32));
    let first = PrimitiveTypes::new(&mut table);
    let second = PrimitiveTypes::new(&mut table);

    assert_eq!(first.unit, unit);
    assert_eq!(first.i32, int);
    assert!(first.iter().eq(second.iter()));
    for (_, id) in first.iter() {
        assert_eq!(table.intern(*table.get(id)), id);
    }
}

#[test]
fn primitive_names_and_ids_are_unique() {
    let mut table = TypeTable::new();
    let primitives = PrimitiveTypes::new(&mut table);
    let mut names = HashSet::new();
    let mut ids = HashSet::new();
    for (name, id) in primitives.iter() {
        assert!(names.insert(name), "duplicate name {name}");
        assert!(ids.insert(id), "duplicate ID for {name}");
    }
}

#[test]
fn integer_pairs_share_width_but_differ_in_signedness() {
    let mut table = TypeTable::new();
    let primitives = PrimitiveTypes::new(&mut table);
    let names: HashMap<_, _> = primitives.iter().collect();
    for (signed, unsigned, width) in [
        ("i8", "u8", IntWidth::W8),
        ("i16", "u16", IntWidth::W16),
        ("i32", "u32", IntWidth::W32),
        ("i64", "u64", IntWidth::W64),
        ("i128", "u128", IntWidth::W128),
        ("isize", "usize", IntWidth::Pointer),
    ] {
        for (name, signedness) in [
            (signed, Signedness::Signed),
            (unsigned, Signedness::Unsigned),
        ] {
            assert_eq!(
                table.get(names[name]),
                &TypeKind::Int(IntType { width, signedness }),
                "{name}"
            );
        }
    }
}

#[test]
fn source_names_resolve_to_the_expected_fields_and_kinds() {
    let mut table = TypeTable::new();
    let p = PrimitiveTypes::new(&mut table);
    let names: HashMap<_, _> = p.iter().collect();
    for (name, id, kind) in [
        ("i32", p.i32, TypeKind::Int(IntType::I32)),
        ("u32", p.u32, TypeKind::Int(IntType::U32)),
        ("f32", p.f32, TypeKind::Float(FloatType::F32)),
        ("f64", p.f64, TypeKind::Float(FloatType::F64)),
        ("bool", p.bool, TypeKind::Bool),
        ("Unit", p.unit, TypeKind::Unit),
    ] {
        assert_eq!(names[name], id);
        assert_eq!(table.get(id), &kind);
    }
    assert!(!names.contains_key("unit"));
}
