use juan_types::{PrimitiveTypes, TypeKind, TypeTable};

use super::{InferKind, InferType::*, InferenceContext, error::InferenceError};

fn fixture() -> (TypeTable, PrimitiveTypes) {
    let mut types = TypeTable::new();
    let primitives = PrimitiveTypes::new(&mut types);
    (types, primitives)
}

#[test]
fn fresh_variables_are_independent_and_unresolved() {
    let (types, p) = fixture();
    let mut ctx = InferenceContext::new(&types, &p);
    let a = ctx.fresh_variable();
    let b = ctx.fresh_variable();
    assert_ne!(a, b);
    assert_eq!(ctx.resolve(a), None);
    ctx.unify(a, a).unwrap();
    ctx.unify(a, Known(p.bool)).unwrap();
    ctx.unify(Known(p.bool), a).unwrap();
    assert_eq!(ctx.resolve(a), Some(p.bool));
    assert_eq!(ctx.resolve(b), None);
}

#[test]
fn binding_checks_every_primitive_in_both_orders() {
    let (types, p) = fixture();
    let mut ctx = InferenceContext::new(&types, &p);
    for (name, ty) in p.iter() {
        let known = Known(ty);
        assert_eq!(ctx.resolve(known), Some(ty));
        ctx.unify(known, known).unwrap();
        let general = ctx.fresh_variable();
        ctx.unify(general, known).unwrap();
        assert_eq!(ctx.resolve(general), Some(ty));

        for reverse in [false, true] {
            let int = ctx.fresh_integer();
            let (lhs, rhs) = if reverse { (known, int) } else { (int, known) };
            let result = ctx.unify(lhs, rhs);
            if matches!(types.get(ty), TypeKind::Int(_)) {
                result.unwrap();
                assert_eq!(ctx.resolve(int), Some(ty), "{name}");
            } else {
                assert!(
                    matches!(result, Err(InferenceError::ConstraintMismatch {
                    expected: InferKind::Integer, found
                }) if found == ty),
                    "{name}"
                );
                assert_eq!(ctx.resolve(int), None);
                ctx.unify(int, Known(p.u8)).unwrap();
            }
        }
    }
}

#[test]
fn mismatches_preserve_operand_order_and_prior_bindings() {
    let (types, p) = fixture();
    let mut ctx = InferenceContext::new(&types, &p);
    let a = ctx.fresh_integer();
    let b = ctx.fresh_integer();
    ctx.unify(a, Known(p.u8)).unwrap();
    ctx.unify(b, Known(p.i32)).unwrap();
    for left in [Known(p.u8), a] {
        for right in [Known(p.i32), b] {
            for (lhs, rhs, want, got) in [(left, right, p.u8, p.i32), (right, left, p.i32, p.u8)] {
                assert!(matches!(
                    ctx.unify(lhs, rhs),
                    Err(InferenceError::TypeMismatch { expected, found })
                        if expected == want && found == got
                ));
                assert_eq!(ctx.resolve(a), Some(p.u8));
                assert_eq!(ctx.resolve(b), Some(p.i32));
            }
        }
    }
}

#[test]
fn failed_union_leaves_both_groups_independent() {
    let (types, p) = fixture();
    for reverse in [false, true] {
        let mut ctx = InferenceContext::new(&types, &p);
        let flag = ctx.fresh_variable();
        let int = ctx.fresh_integer();
        ctx.unify(flag, Known(p.bool)).unwrap();
        let (lhs, rhs) = if reverse { (int, flag) } else { (flag, int) };
        assert!(
            matches!(ctx.unify(lhs, rhs), Err(InferenceError::ConstraintMismatch {
            expected: InferKind::Integer, found
        }) if found == p.bool)
        );
        assert_eq!(ctx.resolve(int), None);
        ctx.unify(int, Known(p.u16)).unwrap();
        assert_eq!(ctx.resolve(int), Some(p.u16));
        assert_eq!(ctx.resolve(flag), Some(p.bool));
    }
}

#[test]
fn binding_before_or_after_union_gives_the_same_result() {
    let (types, p) = fixture();
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut ctx = InferenceContext::new(&types, &p);
        let x = ctx.fresh_integer();
        let y = ctx.fresh_variable();
        let z = ctx.fresh_variable();
        let constraints = [(x, y), (y, z), (z, Known(p.u8))];
        for i in order {
            let (lhs, rhs) = constraints[i];
            ctx.unify(lhs, rhs).unwrap();
        }
        ctx.apply_defaults();
        for var in [x, y, z] {
            assert_eq!(ctx.resolve(var), Some(p.u8), "{order:?}");
        }
    }
}

#[test]
fn defaults_only_affect_unbound_integer_groups_and_are_idempotent() {
    let (types, p) = fixture();
    let mut ctx = InferenceContext::new(&types, &p);
    let general = ctx.fresh_variable();
    let alias = ctx.fresh_variable();
    let int = ctx.fresh_integer();
    let bound = ctx.fresh_integer();
    ctx.unify(alias, int).unwrap();
    ctx.unify(bound, Known(p.i64)).unwrap();
    assert_eq!(ctx.resolve(alias), None);
    for _ in 0..2 {
        ctx.apply_defaults();
        assert_eq!(ctx.resolve(general), None);
        assert_eq!(ctx.resolve(alias), Some(p.i32));
        assert_eq!(ctx.resolve(int), Some(p.i32));
        assert_eq!(ctx.resolve(bound), Some(p.i64));
    }
}

#[test]
fn higher_rank_preserves_the_other_roots_integer_constraint() {
    let (types, p) = fixture();
    for reverse in [false, true] {
        let mut ctx = InferenceContext::new(&types, &p);
        let a = ctx.fresh_variable();
        let b = ctx.fresh_variable();
        let int = ctx.fresh_integer();
        ctx.unify(a, b).unwrap();
        let (lhs, rhs) = if reverse { (int, b) } else { (b, int) };
        ctx.unify(lhs, rhs).unwrap();
        assert!(matches!(
            ctx.unify(a, Known(p.bool)),
            Err(InferenceError::ConstraintMismatch { .. })
        ));
        ctx.unify(b, Known(p.u32)).unwrap();
        assert_eq!(ctx.resolve(int), Some(p.u32));
        assert_eq!(ctx.resolve(a), Some(p.u32));
    }
}

#[test]
fn find_compresses_paths_and_repeated_unions_do_not_raise_rank() {
    let (types, p) = fixture();
    let mut ctx = InferenceContext::new(&types, &p);
    let [a, b, c, d] = std::array::from_fn(|_| ctx.fresh_variable());
    ctx.unify(a, b).unwrap();
    ctx.unify(c, d).unwrap();
    ctx.unify(a, c).unwrap();
    let root = ctx
        .variables
        .indices()
        .find(|&id| ctx.variables[id].parent == id)
        .unwrap();
    assert_eq!(ctx.variables[root].rank, 2);
    for var in [a, b, c, d] {
        let Variable(id) = var else { unreachable!() };
        assert_eq!(ctx.find(id), root);
        assert_eq!(ctx.variables[id].parent, root);
    }
    ctx.unify(d, b).unwrap();
    assert_eq!(ctx.variables[root].rank, 2);
}
