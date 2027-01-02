//! Valid and invalid programs, from source text to checked IR.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "tests fail by panicking, and the sources are fixed"
)]

use karbeat_plugin_ir::{IrErrorKind, Statement, ValueType, compile};

/// Wraps statements in a function with one parameter of each common type.
fn function(body: &str) -> String {
    format!("fn test(x: f32, n: i32, p: ptr, flag: bool) -> void:\n{body}\nend_fn\n")
}

fn error(source: &str) -> IrErrorKind {
    compile(source).unwrap_err().kind
}

fn body_error(body: &str) -> IrErrorKind {
    error(&function(body))
}

fn assert_valid(body: &str) {
    if let Err(error) = compile(&function(body)) {
        panic!("{error}\n{body}");
    }
}

#[test]
fn a_module_keeps_its_items_in_order() {
    let module = compile(
        "
        import daw.filter_create() -> i32
        import daw.filter_process(handle: i32, x: f32) -> f32

        const unity: f32 = 1.0
        export global gain: f32 = unity
        global handle: i32 = 0

        export fn prepare() -> void:
            handle = call daw.filter_create()
        end_fn

        export fn process(
            x: f32, ; one sample
            dry: f32
        ) -> f32:
            y = call daw.filter_process(handle, x)
            y = fma y, gain, dry
            ret y
        end_fn
        ",
    )
    .unwrap();

    assert_eq!(module.imports[1].name, "filter_process");
    assert_eq!(module.globals[0].name, "gain");
    assert!(module.globals[0].exported && !module.globals[1].exported);
    assert_eq!(module.functions[1].locals, [ValueType::F32; 3]);
}

#[test]
fn types_follow_from_operands_and_annotations() {
    assert_valid("y = mul x, 0.5\nz = add y, x");
    assert_valid("y: f64 = cast x\ny = sub 1.0, y");
    assert_valid("big = lt x, 0.0\nbig = not big");
    assert_valid("v: v4f32 = vload p, n align 16\nw = vmul v, v\nvstore p, n, w");
    assert_valid("v = vsplat x\nm = vlt v, v\nv = vselect m, v, v\ny = vextract v, 3");
    assert_valid("q = addr p, n, f64\ncopy q, p, 64\nzero q, n");
    assert_valid("y: f32 = neg inf\ny = nan");

    assert_eq!(
        body_error("y = 1.0"),
        IrErrorKind::TypeNeeded("y".to_owned())
    );
    assert_eq!(
        body_error("y = load p, 0"),
        IrErrorKind::TypeNeeded("y".to_owned())
    );
    assert_eq!(
        body_error("y = add x, n"),
        IrErrorKind::TypeMismatch {
            expected: ValueType::F32,
            found: ValueType::I32
        }
    );
    assert_eq!(
        body_error("y = add x, 1"),
        IrErrorKind::InvalidLiteral {
            literal: "1".to_owned(),
            expected: ValueType::F32
        }
    );
}

#[test]
fn operations_reject_types_they_cannot_use() {
    for (body, op, ty) in [
        ("y = rem x, x", "rem", ValueType::F32),
        ("y = and x, x", "and", ValueType::F32),
        ("y = vadd x, x", "vadd", ValueType::F32),
        ("y = sqrt n", "sqrt", ValueType::I32),
        ("v = vsplat x\nv = add v, v", "add", ValueType::V4F32),
        ("v: v4f32 = load p, 0", "load", ValueType::V4F32),
        ("store p, 0, flag", "store", ValueType::Bool),
    ] {
        assert_eq!(body_error(body), IrErrorKind::InvalidOperand { op, ty });
    }

    assert!(matches!(
        body_error("q: ptr = cast x"),
        IrErrorKind::InvalidConversion { op: "cast", .. }
    ));
    assert!(matches!(
        body_error("y: f64 = bitcast x"),
        IrErrorKind::InvalidConversion { op: "bitcast", .. }
    ));
    assert_eq!(
        body_error("y: f32 = load p, 0 align 8"),
        IrErrorKind::InvalidAlignment(4)
    );
    assert!(matches!(
        body_error("v = vsplat x\ny = vextract v, 4"),
        IrErrorKind::InvalidLane { lanes: 4, .. }
    ));
}

#[test]
fn a_variable_exists_until_its_block_ends() {
    assert_valid("if flag:\ny = x\nelse:\ny: i32 = 1\nend_if");

    for body in [
        "y = add y, x",
        "if flag:\ny = x\nend_if\nx = y",
        "loop l: i in 0..n:\nend_loop\nn = i",
    ] {
        assert!(matches!(body_error(body), IrErrorKind::Undefined(_)));
    }
    assert_eq!(
        body_error("y = x\nif flag:\ny: f32 = 1.0\nend_if"),
        IrErrorKind::AlreadyDefined("y".to_owned())
    );
}

// =====================================
// Every function must finish
// =====================================

#[test]
fn a_loop_counts_from_start_to_end() {
    let module = compile(&function("loop l: i in 0..n step 4:\nend_loop")).unwrap();
    let Statement::Loop(counted) = &module.functions[0].body[0] else {
        panic!("expected a loop");
    };
    assert_eq!(counted.step, 4);

    assert_valid("loop a: i in 0..n:\nloop b: j in i..n:\nbr_if gt x, 1.0, a\nend_loop\nend_loop");
}

#[test]
fn a_loop_needs_a_range() {
    assert!(matches!(
        body_error("loop forever:\nend_loop"),
        IrErrorKind::Expected { .. }
    ));
}

#[test]
fn a_step_must_be_a_positive_constant() {
    for step in ["0", "-1"] {
        assert_eq!(
            body_error(&format!("loop l: i in 0..n step {step}:\nend_loop")),
            IrErrorKind::InvalidStep
        );
    }
    assert_eq!(
        body_error("loop l: i in 0..n step n:\nend_loop"),
        IrErrorKind::InvalidStep
    );
}

#[test]
fn a_loop_counter_cannot_be_assigned() {
    assert_eq!(
        body_error("loop l: i in 0..n:\ni = sub i, 1\nend_loop"),
        IrErrorKind::AssignToCounter("i".to_owned())
    );
}

#[test]
fn a_branch_can_only_leave_a_loop_around_it() {
    let unknown = IrErrorKind::UnknownLabel("l".to_owned());

    // Backward: the loop has already ended.
    assert_eq!(body_error("loop l: i in 0..n:\nend_loop\nbr l"), unknown);
    // Forward: the loop has not started.
    assert_eq!(
        body_error("br_if flag, l\nloop l: i in 0..n:\nend_loop"),
        unknown
    );
}

#[test]
fn recursion_is_rejected() {
    let direct = "fn a() -> void:\ncall a()\nend_fn";
    assert_eq!(error(direct), IrErrorKind::Recursion("a".to_owned()));

    let indirect = "
        fn start() -> void:
            call a()
        end_fn
        fn a() -> void:
            call b()
        end_fn
        fn b() -> void:
            call a()
        end_fn
    ";
    assert_eq!(error(indirect), IrErrorKind::Recursion("a".to_owned()));

    // Two calls to the same function are not recursion.
    let shared = "
        fn start() -> void:
            call a()
            call b()
        end_fn
        fn a() -> void:
            call b()
        end_fn
        fn b() -> void:
        end_fn
    ";
    compile(shared).unwrap();
}

// =====================================
// Functions and blocks
// =====================================

#[test]
fn every_path_returns_a_value() {
    let source = |body: &str| format!("fn f(flag: bool) -> f32:\n{body}\nend_fn");

    compile(&source("if flag:\nret 1.0\nelse:\ntrap\nend_if")).unwrap();
    for body in [
        "if flag:\nret 1.0\nend_if",
        "loop l: i in 0..4:\nret 1.0\nend_loop",
    ] {
        assert_eq!(
            error(&source(body)),
            IrErrorKind::MissingReturn("f".to_owned())
        );
    }
    assert_eq!(
        error(&source("ret")),
        IrErrorKind::MissingReturnValue(ValueType::F32)
    );
    assert_eq!(body_error("ret x"), IrErrorKind::UnexpectedReturnValue);
    assert_eq!(body_error("ret\nnop"), IrErrorKind::Unreachable);
}

#[test]
fn calls_must_match_the_signature() {
    assert!(matches!(
        body_error("call test(x)"),
        IrErrorKind::ArgumentCount {
            expected: 4,
            found: 1,
            ..
        }
    ));
    assert_eq!(
        body_error("call daw.missing()"),
        IrErrorKind::Undefined("missing".to_owned())
    );
    assert_eq!(
        error("import env.now() -> f64"),
        IrErrorKind::ImportOutsideDaw
    );
}

#[test]
fn constants_cannot_be_assigned() {
    assert_eq!(
        error("const a: f32 = 1.0\nfn f() -> void:\na = 2.0\nend_fn"),
        IrErrorKind::AssignToConstant("a".to_owned())
    );
}

#[test]
fn missing_features_are_named() {
    for (body, word) in [
        ("s: ptr = stack State", "stack"),
        ("match n:", "match"),
        ("y: i128 = cast n", "i128"),
        ("y: i32 = sat_cast x", "sat_cast"),
        ("v = vsplat x\ny = vsum v", "vsum"),
    ] {
        assert_eq!(body_error(body), IrErrorKind::NotSupportedYet(word));
    }
    assert_eq!(
        error("struct State:"),
        IrErrorKind::NotSupportedYet("struct")
    );
}

#[test]
fn deep_nesting_is_rejected() {
    let depth = 100_000;
    let source = format!("{}{}", "if flag:\n".repeat(depth), "end_if\n".repeat(depth));
    assert!(matches!(body_error(&source), IrErrorKind::NestedTooDeep(_)));
}

#[test]
fn errors_name_the_line_and_column() {
    let error = compile("fn f(x: f32) -> f32:\n    ret y\nend_fn").unwrap_err();
    assert_eq!(error.to_string(), "2:9: `y` is not defined here");
}
