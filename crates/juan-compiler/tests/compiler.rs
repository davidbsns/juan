use juan_ast::ParsedModule;
use juan_bytecode::{CompiledModule, Opcode, Type};
use juan_compiler::{Compiler, error::CompilerError};
use juan_lexer::Lexer;
use juan_parser::Parser;

#[track_caller]
fn parse(src: &str) -> ParsedModule {
    let mut lexer = Lexer::new(src);
    Parser::new(&mut lexer).unwrap().parse().unwrap()
}

#[track_caller]
fn compile(src: &str) -> CompiledModule {
    Compiler::new().compile(&parse(src), src).unwrap()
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
        let module = compiler.compile(&parse(&src), &src).unwrap();
        assert_eq!(module.name, name);
        assert_eq!(module.lookup.len(), 2);
        for (index, name) in ["z", "a"].into_iter().enumerate() {
            assert_eq!(module.lookup[name] as usize, index);
            assert_eq!(module.functions[index].name, name);
        }
    }
}

#[test]
fn signatures_resolve_parameter_order_and_implicit_unit() {
    let module = compile("module m\nfn f(a: bool, b: i32): i32 => b\nfn g() {}");
    let f = &module.functions[0];
    assert!(matches!(
        f.signature.parameter_types.as_slice(),
        [Type::Bool, Type::I32]
    ));
    assert!(matches!(f.signature.return_type, Type::I32));
    assert_eq!(f.local_count, 2);
    let g = &module.functions[1];
    assert!(g.signature.parameter_types.is_empty());
    assert!(matches!(g.signature.return_type, Type::Unit));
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
        code.finish();
    }
}

#[test]
fn unary_operators_follow_their_operands() {
    let module = compile("module m\nfn f(): i32 => -256\nfn g(): bool => !false");
    let mut code = Code(module.functions[0].chunk.bytes());
    code.op(Opcode::PushInt);
    code.word(256);
    code.op(Opcode::Neg);
    code.finish();
    assert_eq!(
        module.functions[1].chunk.bytes(),
        [
            Opcode::PushBool as u8,
            0,
            Opcode::Not as u8,
            Opcode::Return as u8
        ]
    );
}

#[test]
fn only_discarded_expressions_are_popped() {
    let module = compile("module m\nfn f(): i32 { 9\nlet x: i32 = 11\nx }");
    let mut code = Code(module.functions[0].chunk.bytes());
    code.op(Opcode::PushInt);
    code.word(9);
    code.op(Opcode::Pop);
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
    code.word(1);
    code.op(Opcode::Pop);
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
    code.finish();
}

#[test]
fn recursive_reference_can_target_function_zero() {
    let module = compile("module m\nfn recurse(): i32 => recurse()");
    let mut code = Code(module.functions[0].chunk.bytes());
    code.op(Opcode::Call);
    code.word(0);
    code.word(0);
    code.finish();
}

#[test]
fn branch_targets_point_to_else_and_first_instruction_after_if() {
    let module = compile("module m\nfn f(flag: bool): i32 => 1 + if flag { 2 } else { 3 }");
    let mut code = Code(module.functions[0].chunk.bytes());
    code.op(Opcode::PushInt);
    code.word(1);
    code.op(Opcode::LoadLocal);
    code.word(0);
    code.op(Opcode::JumpIfFalse);
    code.word(25); // else: PushInt 3
    code.op(Opcode::PushInt);
    code.word(2);
    code.op(Opcode::Jump);
    code.word(30); // join: Add
    code.op(Opcode::PushInt);
    code.word(3);
    code.op(Opcode::Add);
    code.finish();
}

#[test]
fn missing_else_emits_a_unit_fallback() {
    let module = compile("module m\nfn f(flag: bool) { if flag {} }");
    let mut code = Code(module.functions[0].chunk.bytes());
    code.op(Opcode::LoadLocal);
    code.word(0);
    code.op(Opcode::JumpIfFalse);
    code.word(16);
    code.op(Opcode::PushUnit);
    code.op(Opcode::Jump);
    code.word(17);
    code.op(Opcode::PushUnit);
    code.finish();
}

#[track_caller]
fn check_error(src: &str, code: &str, target: &str) {
    let err = Compiler::new().compile(&parse(src), src).unwrap_err();
    let offset = src.rfind(target).unwrap();
    assert_eq!(err.span.range(), offset..offset + target.len(), "{src}");
    let diagnostic = err.into_diagnostic();
    assert_eq!(diagnostic.code, Some(code), "{src}");
    assert_eq!(diagnostic.primary_span.text(src), target);
    assert!(
        diagnostic
            .labels
            .iter()
            .any(|label| label.span == diagnostic.primary_span)
    );
}

#[test]
fn duplicates_highlight_the_second_declaration() {
    for (src, code) in [
        ("module m\nfn f(dup: i32, dup: bool) {}", "E0201"),
        ("module m\nfn dup() {}\nfn dup() {}", "E0202"),
        (
            "module m\nfn f() { let dup: i32 = 1\nlet dup: i32 = 2 }",
            "E0203",
        ),
    ] {
        check_error(src, code, "dup");
    }
}

#[test]
fn unresolved_names_distinguish_local_reads_from_calls() {
    check_error("module m\nfn f() => missing", "E0204", "missing");
    check_error("module m\nfn f() => missing(1)", "E0205", "missing");
}

#[test]
fn invalid_call_targets_highlight_only_the_callee() {
    for target in ["42", "true", "{ 1 }", "f()"] {
        let src = format!("module m\nfn f() => {target}(2)");
        check_error(&src, "E0206", target);
    }
}

#[test]
fn arity_error_highlights_the_call_and_reports_both_counts() {
    let src = "module m\nfn add(a: i32, b: i32): i32 => a+b\nfn f() => add(5)";
    let err = Compiler::new().compile(&parse(src), src).unwrap_err();
    assert!(matches!(&err.kind, CompilerError::ArgumentCountMismatch {
        name, expected: 2, actual: 1
    } if name == "add"));
    let diagnostic = err.into_diagnostic();
    assert_eq!(diagnostic.code, Some("E0207"));
    assert_eq!(diagnostic.primary_span.start(), src.rfind("add").unwrap());
    assert_eq!(diagnostic.primary_span.text(src), "add");
    assert!(
        diagnostic
            .labels
            .iter()
            .any(|label| label.span == diagnostic.primary_span)
    );
}

#[test]
fn unknown_types_highlight_the_type_in_either_signature_position() {
    for src in [
        "module m\nfn f(x: Missing) {}",
        "module m\nfn f(): Missing => 0",
    ] {
        check_error(src, "E0208", "Missing");
    }
}
