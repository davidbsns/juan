use juan_ast::{BinaryOp, UnaryOp};
use juan_ir::{
    Constant, Function, InstructionKind, MachineType, Module, Operand, Rvalue, TerminatorKind::*,
};
use juan_parser::Parser;
use juan_sema::analyzer::Analyzer;
use juan_span::Interner;
use juan_types::{IntType, TypeKind};
use proptest::prelude::*;

fn lower(src: &str) -> (Module, Interner) {
    let mut names = Interner::new();
    let parsed = Parser::new(src, &mut names).unwrap().parse().unwrap();
    let sema = Analyzer::new(&parsed, &mut names).analyze().unwrap();
    (juan_ir::lower(sema, &mut names), names)
}

fn single(decl: &str) -> Function {
    let (module, _) = lower(&format!("module test\n{decl}"));
    assert_eq!(module.functions.len(), 1);
    module.functions.into_iter().next().unwrap()
}

fn int(bits: u128, ty: IntType) -> Operand {
    Operand::Constant(Constant::Int { bits, ty })
}

#[test]
fn dotted_module_preserves_function_ids_signatures_and_spans() {
    let src =
        "module game.math\nfn first(x: i16): i16 => ((second))(x)\nfn second(y: i16): i16 => y";
    let (module, names) = lower(src);
    assert_eq!(names.resolve(module.name), "game.math");
    let first = &module.functions.raw[0];
    assert_eq!(names.resolve(first.name), "first");
    assert_eq!(first.span.text(src), src.lines().nth(1).unwrap());
    let sig = &first.signature;
    assert_eq!(sig.parameter_types, [sig.return_type]);
    assert_eq!(module.types[sig.return_type], TypeKind::Int(IntType::I16));
    let call = &first.blocks.raw[0].terminator;
    assert_eq!(call.span.text(src), "((second))(x)");
    let Call {
        function,
        arguments,
        destination,
        target,
    } = &call.kind
    else {
        panic!("{call:?}")
    };
    assert_eq!(function.raw(), 1);
    assert_eq!(names.resolve(module.functions[*function].name), "second");
    assert_eq!(
        arguments,
        &[Operand::Local(
            first.locals.iter_enumerated().next().unwrap().0
        )]
    );
    assert_eq!(first.locals[*destination].ty, first.return_type);
    assert_eq!(
        first.blocks[*target].terminator.kind,
        Return(Operand::Local(*destination))
    );
}

#[test]
fn signed_minima_and_grouped_literals_lower_without_a_runtime_negation() {
    for (width, ty) in [
        (8, IntType::I8),
        (16, IntType::I16),
        (32, IntType::I32),
        (64, IntType::I64),
        (128, IntType::I128),
    ] {
        let magnitude = 1u128 << (width - 1);
        let f = single(&format!("fn min(): i{width} => -(({magnitude}))"));
        assert!(f.locals.is_empty());
        assert_eq!(f.blocks.len(), 1);
        assert!(f.blocks.raw[0].instructions.is_empty());
        assert_eq!(f.blocks.raw[0].terminator.kind, Return(int(magnitude, ty)));
    }
}

proptest! {
    #[test]
    fn i32_literals_preserve_their_twos_complement_bits(value in any::<i32>()) {
        let f = single(&format!("fn f(): i32 => {value}"));
        prop_assert_eq!(&f.blocks.raw[0].terminator.kind, &Return(int(value as u32 as u128, IntType::I32)));
    }
}

#[test]
fn shadowed_locals_precede_temporaries_and_keep_their_bindings() {
    let src = "module m\nfn f(x: i32): i32 { let x = -x\nx + 2 }";
    let (module, _) = lower(src);
    let f = &module.functions.raw[0];
    let block = &f.blocks.raw[0];
    let [neg, store, add] = block.instructions.as_slice() else {
        panic!("{block:?}")
    };
    let InstructionKind::Assign {
        destination: tmp,
        value:
            Rvalue::Unary {
                op: UnaryOp::Neg,
                operand: Operand::Local(param),
            },
    } = neg.kind
    else {
        panic!("{neg:?}")
    };
    assert_eq!((param.raw(), tmp.raw()), (0, 2));
    assert_eq!(neg.span.text(src), "-x");
    let InstructionKind::Assign {
        destination: shadow,
        value,
    } = store.kind;
    assert_eq!(shadow.raw(), 1);
    assert_eq!(value, Rvalue::Use(Operand::Local(tmp)));
    let InstructionKind::Assign { destination, value } = add.kind;
    assert_eq!(
        value,
        Rvalue::Binary {
            op: BinaryOp::Add,
            lhs: Operand::Local(shadow),
            rhs: int(2, IntType::I32)
        }
    );
    assert_eq!(add.span.text(src), "x + 2");
    assert_eq!(block.terminator.kind, Return(Operand::Local(destination)));
}

#[test]
fn both_value_branches_write_the_same_result_before_returning() {
    let f = single("fn sign(x: i32): i32 => if x < 0 { -1 } else { 1 }");
    let entry = &f.blocks.raw[0];
    let Branch {
        condition: Operand::Local(cond),
        then_block,
        else_block,
    } = entry.terminator.kind
    else {
        panic!("{entry:?}")
    };
    assert_eq!(f.locals[cond].ty, MachineType::Bool);
    assert_ne!(then_block, else_block);
    for (id, bits) in [(then_block, u32::MAX as u128), (else_block, 1)] {
        let block = &f.blocks[id];
        let Goto(join) = block.terminator.kind else {
            panic!("{block:?}")
        };
        let Return(Operand::Local(result)) = f.blocks[join].terminator.kind else {
            panic!("missing result")
        };
        assert_eq!(
            block.instructions[0].kind,
            InstructionKind::Assign {
                destination: result,
                value: Rvalue::Use(int(bits, IntType::I32))
            }
        );
    }
    assert_eq!(
        f.blocks[then_block].terminator.kind,
        f.blocks[else_block].terminator.kind
    );
}

#[test]
fn nested_calls_evaluate_arguments_left_to_right_and_resume_in_the_branch() {
    let src = "module m\nfn main(flag: bool): i32 => if flag { sub(one(), two()) } else { 0 }
fn one(): i32 => 1
fn two(): i32 => 2
fn sub(a: i32, b: i32): i32 => a - b";
    let (m, names) = lower(src);
    let f = &m.functions.raw[0];
    let Branch {
        then_block,
        else_block,
        ..
    } = f.blocks.raw[0].terminator.kind
    else {
        panic!()
    };
    let mut current = then_block;
    let mut results = Vec::new();
    for name in ["one", "two", "sub"] {
        let Call {
            function,
            arguments,
            destination,
            target,
        } = &f.blocks[current].terminator.kind
        else {
            panic!("missing {name}")
        };
        assert_eq!(names.resolve(m.functions[*function].name), name);
        if name == "sub" {
            assert_eq!(arguments, &results);
        } else {
            assert!(arguments.is_empty());
        }
        results.push(Operand::Local(*destination));
        current = *target;
    }
    let end = &f.blocks[current];
    assert_eq!(end.terminator.kind, f.blocks[else_block].terminator.kind);
    let InstructionKind::Assign { value, .. } = end.instructions[0].kind;
    assert_eq!(value, Rvalue::Use(results[2]));
}

#[test]
fn discarded_if_keeps_calls_and_needs_no_result_slot() {
    let (m, _) = lower("module m\nfn f(flag: bool) { if flag { g() }\n{} }\nfn g(): i32 => 42");
    let f = &m.functions.raw[0];
    let Branch {
        then_block,
        else_block,
        ..
    } = f.blocks.raw[0].terminator.kind
    else {
        panic!()
    };
    let Call { target, .. } = f.blocks[then_block].terminator.kind else {
        panic!()
    };
    assert_eq!(f.locals.len(), 2);
    for id in [target, else_block] {
        let block = &f.blocks[id];
        assert!(block.instructions.is_empty());
        let Goto(join) = block.terminator.kind else {
            panic!()
        };
        assert_eq!(
            f.blocks[join].terminator.kind,
            Return(Operand::Constant(Constant::Unit))
        );
    }
}
