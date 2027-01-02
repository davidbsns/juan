use std::process::Command;

fn dev(args: &[&str], success: bool) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_juan-dev"))
        .args(args)
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        output.status.success(),
        success,
        "{args:?} {stdout} {stderr}"
    );
    assert!(!stderr.contains("panicked"), "{stderr}");
    stdout + &stderr
}

const SAMPLE: &str = "tests/example.juan";

#[test]
fn semantic_errors_block_check_ir_and_bytecode_but_allow_ast_inspection() {
    let file = "tests/undefined.juan";
    assert!(dev(&["ast", file], true).contains("Identifier missing"));
    for command in ["check", "ir", "bytecode"] {
        let output = dev(&[command, file], false);
        assert!(
            output.contains("E0204") && output.contains("missing"),
            "{output}"
        );
    }
}

#[test]
fn tokens_show_ranges_kinds_and_escaped_text() {
    let text = dev(&["tokens", SAMPLE], true);
    assert!(text.lines().any(|line| line.starts_with("0..6")
        && line.contains("Identifier")
        && line.ends_with("\"module\"")));
    assert!(text.lines().any(|line| line.starts_with("6..7")
        && line.contains("Whitespace")
        && line.ends_with("\" \"")));
    assert!(text.contains("\\n"));
    assert!(text.contains("Eof"));
}

#[test]
fn ast_shows_named_expressions() {
    let tree = dev(&["ast", SAMPLE], true);
    let start = include_str!("example.juan").find("((0))").unwrap();
    for (offset, role, kind) in [
        (0, "body", "Group"),
        (1, "inner", "Group"),
        (2, "inner", "Literal Int(0)"),
    ] {
        let span = (start + offset)..(start + 5 - offset);
        assert!(tree.contains(&format!("{role} {span:?} {kind}")), "{tree}");
    }
    for part in [
        "Module demo",
        "Function main",
        "Binary Div",
        "Identifier zero",
    ] {
        assert!(tree.contains(part), "{tree}");
    }
}

#[test]
fn ir_shows_typed_values_calls_and_control_flow() {
    let ir = dev(&["ir", SAMPLE], true);
    for part in [
        "Module demo",
        "fn #0 zero() -> i32",
        "fn #1 main() -> i32",
        "bb0:",
        "branch true -> true: bb1, false: bb2",
        "call #0 zero() -> bb",
        "goto bb",
        "Div(",
        "return 0i32",
    ] {
        assert!(ir.contains(part), "{part} missing from {ir}");
    }
    let start = include_str!("example.juan").rfind("zero()").unwrap();
    assert!(
        ir.lines().any(|line| line.contains("call #0 zero()")
            && line.ends_with(&format!("@{start}..{}", start + 6))),
        "{ir}"
    );
}

#[test]
fn ir_shows_signed_minimum_and_unsigned_maximum_before_bytecode_selection() {
    let ir = dev(&["ir", "tests/integers.juan"], true);
    assert!(ir.contains("fn #0 choose(_0: bool) -> i8"), "{ir}");
    assert!(ir.contains("= -128i8"), "{ir}");
    assert!(ir.contains("return 255u8"), "{ir}");
}

#[test]
fn disassembly_keeps_integer_width_and_signedness() {
    let code = dev(&["bytecode", "tests/integers.juan"], true);
    for (op, value) in [("PushI8", "-128"), ("PushI8", "127"), ("PushU8", "255")] {
        assert!(
            code.lines()
                .any(|line| line.split_whitespace().skip(1).eq([op, value])),
            "{code}"
        );
    }
}

#[test]
fn disassembly_resolves_calls_and_jumps() {
    let code = dev(&["bytecode", SAMPLE], true);
    for part in [
        "0000",
        "JumpIfTrue",
        "StoreLocal",
        "LoadLocal",
        "-> 00",
        "#0 zero (0 args)",
        "Div",
        "Return",
    ] {
        assert!(code.contains(part), "{code}");
    }
}

#[test]
fn check_does_not_execute_division_by_zero() {
    assert!(dev(&["check", SAMPLE], true).contains("Checked demo"));
}

#[test]
fn span_uses_byte_start_and_length() {
    assert!(dev(&["span", SAMPLE, "7", "4"], true).contains("Bytes 7..11"));
    for offset in ["-1", "999", "4294967295"] {
        assert!(dev(&["span", SAMPLE, offset, "4"], false).contains("invalid byte range"));
    }
}

#[test]
fn usage_and_file_errors_exit_cleanly() {
    assert!(dev(&["--help"], true).contains("Usage"));
    assert!(dev(&["tokens", SAMPLE, "extra"], false).contains("Usage"));
    assert!(dev(&["check", "missing.juan"], false).contains("missing.juan"));
}

#[test]
fn raw_tokens_show_invalid_characters_and_check_reports_them() {
    let tokens = dev(&["tokens", "Cargo.toml"], true);
    assert!(tokens.contains("Unknown"));
    assert!(tokens.contains("Eof"));
    assert!(dev(&["check", "Cargo.toml"], false).contains("E0001"));
}
