use juan_ast::ParsedModule;
use juan_bytecode::{CompiledModule, Opcode};
use juan_compiler::Compiler;
use juan_parser::Parser;
use juan_sema::analyzer::Analyzer;
use juan_span::Interner;
use juan_types::{FunctionId, IntType, TypeKind};

#[track_caller]
fn parse(src: &str) -> (ParsedModule, Interner) {
    let mut interner = Interner::new();
    let parsed = Parser::new(src, &mut interner).unwrap().parse().unwrap();
    (parsed, interner)
}

#[track_caller]
fn compile(src: &str) -> CompiledModule {
    let (parsed, mut interner) = parse(src);
    let semantic = Analyzer::new(&parsed, &mut interner).analyze().unwrap();
    let module = juan_ir::lower(semantic, &mut interner);
    Compiler::new().compile(module, &interner).unwrap()
}

// Read only the operands expected by each test. Any extra bytes fail finish().
struct Code<'a>(&'a [u8]);

impl Code<'_> {
    #[track_caller]
    fn op(&mut self, expected: Opcode) {
        let (&byte, rest) = self.0.split_first().expect("missing opcode");
        assert_eq!(Opcode::try_from(byte).unwrap(), expected);
        self.0 = rest;
    }

    #[track_caller]
    fn word(&mut self, expected: u32) {
        let (bytes, rest) = self.0.split_first_chunk().expect("missing operand");
        assert_eq!(u32::from_le_bytes(*bytes), expected);
        self.0 = rest;
    }

    #[track_caller]
    fn local(&mut self, op: Opcode, slot: u32) {
        self.op(op);
        self.word(slot);
    }

    #[track_caller]
    fn finish(mut self) {
        self.op(Opcode::Return);
        assert!(self.0.is_empty(), "trailing bytes: {:?}", self.0);
    }
}

#[test]
fn function_ids_follow_declaration_order_and_reset_between_modules() {
    let compiler = Compiler::new();
    for name in ["game.math", "other"] {
        let src = format!("module {name}\nfn z() {{}}\nfn a() {{}}");
        let (parsed, mut interner) = parse(&src);
        let analyzed = Analyzer::new(&parsed, &mut interner).analyze().unwrap();
        let ir = juan_ir::lower(analyzed, &mut interner);
        let module = compiler.compile(ir, &interner).unwrap();
        assert_eq!(module.name, name);
        assert_eq!(module.lookup.len(), 2);
        for (index, name) in ["z", "a"].into_iter().enumerate() {
            assert_eq!(module.lookup[name], FunctionId::new(index));
            assert_eq!(module.functions[module.lookup[name]].name, name);
        }
    }
}

#[test]
fn signatures_resolve_parameter_order_and_implicit_unit() {
    let module = compile("module m\nfn f(a: bool, b: i32): i32 => b\nfn g() {}");
    let f = &module.functions[0];
    let kind = |id: &juan_types::TypeId| module.types[*id];
    assert!(
        f.signature
            .parameter_types
            .iter()
            .map(kind)
            .eq([TypeKind::Bool, TypeKind::Int(IntType::I32)])
    );
    assert_eq!(kind(&f.signature.return_type), TypeKind::Int(IntType::I32));
    assert_eq!(f.local_count, 2);
    let g = &module.functions[1];
    assert!(g.signature.parameter_types.is_empty());
    assert_eq!(kind(&g.signature.return_type), TypeKind::Unit);
    assert_eq!(g.local_count, 0);
}

#[test]
fn binary_operators_emit_left_then_right_then_the_instruction() {
    use Opcode::*;
    for (symbol, op, ty) in [
        ("+", Add, "i32"),
        ("-", Sub, "i32"),
        ("*", Mul, "i32"),
        ("/", Div, "i32"),
        ("%", Rem, "i32"),
        ("==", Eq, "bool"),
        ("!=", Ne, "bool"),
        ("<", Lt, "bool"),
        ("<=", Le, "bool"),
        (">", Gt, "bool"),
        (">=", Ge, "bool"),
    ] {
        let src = format!("module m\nfn f(a: i32, b: i32): {ty} => a {symbol} b");
        let module = compile(&src);
        let mut code = Code(module.functions[0].chunk.bytes());
        code.op(LoadLocal);
        code.word(0);
        code.op(LoadLocal);
        code.word(1);
        code.op(op);
        code.local(StoreLocal, 2);
        code.local(LoadLocal, 2);
        code.finish();
    }
}

#[test]
fn unary_operators_follow_their_operands() {
    let module = compile("module m\nfn f(n: i32): i32 => -n\nfn g(): bool => !false");
    let mut neg = Code(module.functions[0].chunk.bytes());
    neg.local(Opcode::LoadLocal, 0);
    neg.op(Opcode::Neg);
    neg.local(Opcode::StoreLocal, 1);
    neg.local(Opcode::LoadLocal, 1);
    neg.finish();
    let mut not = Code(module.functions[1].chunk.bytes());
    not.op(Opcode::PushBool);
    let (&value, rest) = not.0.split_first().unwrap();
    assert_eq!(value, 0);
    not.0 = rest;
    not.op(Opcode::Not);
    not.local(Opcode::StoreLocal, 0);
    not.local(Opcode::LoadLocal, 0);
    not.finish();
}

#[test]
fn negative_constants_are_emitted_as_signed_bits_without_neg() {
    for value in [-256, i32::MIN] {
        let module = compile(&format!("module m\nfn f(): i32 => {value}"));
        let mut code = Code(module.functions[0].chunk.bytes());
        code.op(Opcode::PushInt);
        code.word(value as u32);
        code.finish();
    }
}

#[test]
fn discarded_literal_needs_no_stack_operations() {
    let module = compile("module m\nfn f(): i32 { 9\nlet x: i32 = 11\nx }");
    let mut code = Code(module.functions[0].chunk.bytes());
    code.op(Opcode::PushInt);
    code.word(11);
    code.op(Opcode::StoreLocal);
    code.word(0);
    code.op(Opcode::LoadLocal);
    code.word(0);
    code.finish();
}

#[test]
fn empty_block_and_declaration_tail_produce_unit() {
    let module = compile("module m\nfn f() {}\nfn g() { let x: i32 = 1 }");
    let mut empty = Code(module.functions[0].chunk.bytes());
    empty.op(Opcode::PushUnit);
    empty.finish();
    let mut decl = Code(module.functions[1].chunk.bytes());
    decl.op(Opcode::PushInt);
    decl.word(1);
    decl.op(Opcode::StoreLocal);
    decl.word(0);
    decl.op(Opcode::PushUnit);
    decl.finish();
}

#[test]
fn shadow_initializer_and_outer_tail_read_the_parameter_slot() {
    let module = compile("module m\nfn f(x: i32): i32 { { let x: i32 = x\nx }\nx }");
    let f = &module.functions[0];
    assert_eq!(f.local_count, 2);
    let mut code = Code(f.chunk.bytes());
    code.op(Opcode::LoadLocal);
    code.word(0);
    code.op(Opcode::StoreLocal);
    code.word(1);
    code.op(Opcode::LoadLocal);
    code.word(0);
    code.finish();
}

#[test]
fn forward_call_encodes_callee_id_before_argument_count() {
    let module = compile("module m\nfn f(): i32 => sub(8, 3)\nfn sub(x: i32, y: i32): i32 => x-y");
    let mut code = Code(module.functions[0].chunk.bytes());
    for value in [8, 3] {
        code.op(Opcode::PushInt);
        code.word(value);
    }
    code.op(Opcode::Call);
    code.word(1);
    code.word(2);
    code.local(Opcode::StoreLocal, 0);
    code.op(Opcode::Jump);
    code.word(29);
    code.local(Opcode::LoadLocal, 0);
    code.finish();
}

#[test]
fn recursive_reference_can_target_function_zero() {
    let module = compile("module m\nfn recurse(): i32 => recurse()");
    let mut code = Code(module.functions[0].chunk.bytes());
    code.op(Opcode::Call);
    code.word(0);
    code.word(0);
    code.local(Opcode::StoreLocal, 0);
    code.op(Opcode::Jump);
    code.word(19);
    code.local(Opcode::LoadLocal, 0);
    code.finish();
}

#[test]
fn branch_targets_point_to_both_arms_and_the_shared_join() {
    use Opcode::*;
    let module = compile("module m\nfn f(flag: bool): i32 => 1 + if flag { 2 } else { 3 }");
    let mut code = Code(module.functions[0].chunk.bytes());
    code.local(LoadLocal, 0);
    code.op(JumpIfTrue);
    code.word(15);
    code.op(Jump);
    code.word(30);
    for value in [2, 3] {
        code.op(PushInt);
        code.word(value);
        code.local(StoreLocal, 1);
        code.op(Jump);
        code.word(45);
    }
    code.op(PushInt);
    code.word(1);
    code.local(LoadLocal, 1);
    code.op(Add);
    code.local(StoreLocal, 2);
    code.local(LoadLocal, 2);
    code.finish();
}

#[test]
fn missing_else_returns_unit_at_the_join() {
    let module = compile("module m\nfn f(flag: bool) { if flag {} }");
    let mut code = Code(module.functions[0].chunk.bytes());
    code.local(Opcode::LoadLocal, 0);
    code.op(Opcode::JumpIfTrue);
    code.word(15);
    for target in [20, 25, 25] {
        code.op(Opcode::Jump);
        code.word(target);
    }
    code.op(Opcode::PushUnit);
    code.finish();
}
