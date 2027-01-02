//! Runs single operations and loops, and compares them with Rust.
#![allow(
    clippy::unwrap_used,
    clippy::as_conversions,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "tests fail by panicking, and their numbers are small and fixed"
)]

mod support;

use std::fmt::Debug;

use support::{Program, engine, to_wasm};
use wasmtime::{Linker, Module, WasmParams, WasmResults, WasmTy};

/// Runs `body` as a function with the given signature.
fn run<P: WasmParams, R: WasmResults>(signature: &str, body: &str, parameters: P) -> R {
    let source = format!("export fn test{signature}:\n{body}\nend_fn");
    Program::new(&source, 1024).call("test", parameters)
}

fn unary<T: WasmParams + WasmResults>(ty: &str, op: &str, value: T) -> T {
    run(
        &format!("(a: {ty}) -> {ty}"),
        &format!("y = {op} a\nret y"),
        value,
    )
}

fn binary<T: WasmTy>(ty: &str, op: &str, a: T, b: T) -> T {
    run(
        &format!("(a: {ty}, b: {ty}) -> {ty}"),
        &format!("y = {op} a, b\nret y"),
        (a, b),
    )
}

/// Applies a vector operation to two lanes and returns both results.
fn vector(op: &str, a: f64, b: f64) -> (f64, f64) {
    let body = format!(
        "x: v2f64 = vload p, 0
        y: v2f64 = vload p, 2
        z: v2f64 = {op}
        vstore p, 0, z"
    );
    let source = format!("export fn test(p: ptr) -> void:\n{body}\nend_fn");
    let mut program = Program::new(&source, 1024);

    let input = [a, -a, b, b];
    let bytes = bytemuck::cast_slice(&input);
    program.memory.data_mut(&mut program.store)[..32].copy_from_slice(bytes);
    program.call::<i32, ()>("test", 0);

    let output: &[f64] = bytemuck::cast_slice(&program.memory.data(&program.store)[..16]);
    (output[0], output[1])
}

fn assert_all<T: PartialEq + Debug>(results: impl IntoIterator<Item = (T, T)>) {
    for (position, (actual, expected)) in results.into_iter().enumerate() {
        assert_eq!(actual, expected, "case {position}");
    }
}

// =====================================
// Single operations
// =====================================

#[test]
fn float_math_matches_rust() {
    let (a, b) = (-2.5_f32, 0.3_f32);
    assert_all([
        (binary("f32", "add", a, b), a + b),
        (binary("f32", "sub", a, b), a - b),
        (binary("f32", "mul", a, b), a * b),
        (binary("f32", "div", a, b), a / b),
        (binary("f32", "min", a, b), a),
        (binary("f32", "max", a, b), b),
        (binary("f32", "copysign", b, a), -b),
        (unary("f32", "neg", a), -a),
        (unary("f32", "abs", a), 2.5),
        (unary("f32", "floor", a), -3.0),
        (unary("f32", "ceil", a), -2.0),
        (unary("f32", "ftrunc", a), -2.0),
        // Halfway cases go to the even number.
        (unary("f32", "round", a), -2.0),
        (unary("f32", "sqrt", b), b.sqrt()),
    ]);

    let (x, y) = (0.1_f64, 3.0_f64);
    let fma: f64 = run(
        "(a: f64, b: f64, c: f64) -> f64",
        "y = fma a, b, c\nret y",
        (x, y, -0.3),
    );
    assert_eq!(fma, x * y + -0.3, "two roundings, not one");

    for (value, clamped) in [(-9.0, -1.0), (0.5, 0.5), (9.0, 1.0)] {
        let body = "y = clamp a, -1.0, 1.0\nret y";
        assert_eq!(run::<f64, f64>("(a: f64) -> f64", body, value), clamped);
    }
}

#[test]
fn integer_math_follows_the_sign_of_the_type() {
    assert_all([
        (binary("i32", "div", -7, 2), -3),
        (binary("i32", "rem", -7, 2), -1),
        (binary("i32", "shr", -8, 1), -4),
        (binary("i32", "min", -1, 1), -1),
        (binary("i32", "max", -1, 1), 1),
        (binary("i32", "shl", 3, 2), 12),
        (binary("i32", "and", 6, 3), 2),
        (binary("i32", "or", 6, 3), 7),
        (binary("i32", "xor", 6, 3), 5),
        (unary("i32", "neg", 5), -5),
        (unary("i32", "abs", -5), 5),
        (unary("i32", "not", 0), -1),
    ]);
    assert_all([
        (binary("u32", "div", u32::MAX, 2), u32::MAX / 2),
        (binary("u32", "rem", u32::MAX, 10), 5),
        (binary("u32", "shr", 1 << 31, 31), 1),
        (binary("u32", "min", u32::MAX, 1), 1),
        (binary("u32", "max", u32::MAX, 1), u32::MAX),
        (binary("u32", "rotl", 1 << 31, 1), 1),
        (binary("u32", "rotr", 1, 1), 1 << 31),
    ]);
    assert_all([
        (binary("i64", "mul", 1 << 40, -3), -3_i64 << 40),
        (unary("i64", "abs", i64::MIN + 1), i64::MAX),
        (binary("i64", "min", -1, 1), -1),
    ]);
    assert_eq!(binary("u64", "max", u64::MAX, 1), u64::MAX);

    for (value, clamped) in [(-9, -2), (1, 1), (9, 3)] {
        let body = "y = clamp a, -2, 3\nret y";
        assert_eq!(run::<i32, i32>("(a: i32) -> i32", body, value), clamped);
    }
}

#[test]
fn comparisons_follow_the_sign_of_the_type() {
    let less = |ty: &str| -> i32 {
        run(
            &format!("(a: {ty}, b: {ty}) -> bool"),
            "y = lt a, b\nret y",
            (-1, 1),
        )
    };
    assert_eq!(less("i32"), 1);
    assert_eq!(less("u32"), 0);

    let body = "
        if ge a, 0.0:
            y = select true, a, 0.0
            ret y
        else:
            y = select false, a, 0.5
            ret y
        end_if";
    assert_eq!(run::<f32, f32>("(a: f32) -> f32", body, 2.0), 2.0);
    assert_eq!(run::<f32, f32>("(a: f32) -> f32", body, -2.0), 0.5);
}

#[test]
fn casts_clamp_instead_of_trapping() {
    let to_i32 = |value: f64| -> i32 { run("(a: f64) -> i32", "y: i32 = cast a\nret y", value) };
    assert_all([
        (to_i32(-1.9), -1),
        (to_i32(1e300), i32::MAX),
        (to_i32(f64::NEG_INFINITY), i32::MIN),
        (to_i32(f64::NAN), 0),
    ]);

    let to_u32: u32 = run("(a: f32) -> u32", "y: u32 = cast a\nret y", -5.0_f32);
    assert_eq!(to_u32, 0);
    let signed: f64 = run("(a: i32) -> f64", "y: f64 = cast a\nret y", -1);
    let unsigned: f64 = run("(a: u32) -> f64", "y: f64 = cast a\nret y", u32::MAX);
    assert_eq!((signed, unsigned), (-1.0, 4_294_967_295.0));
    let extended: i64 = run("(a: i32) -> i64", "y: i64 = cast a\nret y", -1);
    assert_eq!(extended, -1);
    let bits: u32 = run("(a: f32) -> u32", "y: u32 = bitcast a\nret y", 1.0_f32);
    assert_eq!(bits, 1.0_f32.to_bits());
}

#[test]
fn vectors_match_scalars_in_every_lane() {
    let (a, b) = (1.7, 0.4);
    assert_all([
        (vector("vadd x, y", a, b), (a + b, -a + b)),
        (vector("vsub x, y", a, b), (a - b, -a - b)),
        (vector("vmul x, y", a, b), (a * b, -a * b)),
        (vector("vdiv x, y", a, b), (a / b, -a / b)),
        (vector("vmin x, y", a, b), (b, -a)),
        (vector("vmax x, y", a, b), (a, b)),
        (vector("vcopysign y, x", a, b), (b, -b)),
        (vector("vneg x", a, b), (-a, a)),
        (vector("vabs x", a, b), (a, a)),
        (vector("vfloor x", a, b), (1.0, -2.0)),
        (vector("vceil x", a, b), (2.0, -1.0)),
        (vector("vtrunc x", a, b), (1.0, -1.0)),
        (vector("vround x", a, b), (2.0, -2.0)),
        (vector("vsqrt y", a, b), (b.sqrt(), b.sqrt())),
        (vector("vfma x, y, y", a, b), (a * b + b, -a * b + b)),
        (vector("vclamp x, y, y", a, b), (b, b)),
        (vector("vzero", a, b), (0.0, 0.0)),
    ]);
}

#[test]
fn masks_choose_between_lanes() {
    let body = "
        v = vsplat a
        v = vreplace v, 2, 9.0
        limit: v4f32 = vsplat 5.0
        high = vgt v, limit
        low = vnot high
        v = vselect low, v, limit
        first = vextract v, 0
        third = vextract v, 2
        y = add first, third
        ret y";
    assert_eq!(run::<f32, f32>("(a: f32) -> f32", body, 1.0), 6.0);
}

#[test]
fn memory_is_indexed_by_element() {
    let body = "
        store p, 1, a
        store p, n, a
        q = addr p, 2, f64
        copy q, p, 16
        zero p, 16
        x: f64 = load q, 1
        y: f64 = load p, 3
        z: f64 = load p, 1
        x = add x, y
        x = add x, z
        ret x";
    let sum: f64 = run("(p: ptr, n: i32, a: f64) -> f64", body, (64, 0, 1.5));
    assert_eq!(sum, 3.0);
}

// =====================================
// Loops, calls, and globals
// =====================================

/// How often a loop over `range` runs. `n` is the parameter.
fn rounds<T: WasmTy>(ty: &str, range: &str, n: T) -> i32 {
    let body = format!(
        "count: i32 = 0
        loop l: i in {range}:
            count = add count, 1
        end_loop
        ret count"
    );
    run(&format!("(n: {ty}) -> i32"), &body, n)
}

#[test]
fn loops_run_the_expected_number_of_times() {
    for n in [-3, 0, 1, 2, 7, 8, 9] {
        let expected = n.max(0);
        assert_eq!(rounds("i32", "0..n", n), expected);
        assert_eq!(rounds("i32", "0..n step 4", n), (expected + 3) / 4);
    }
    assert_eq!(rounds("i32", "-2..n", 2), 4);
}

/// Adding the step would pass the largest number here, wrap around, and never end.
#[test]
fn loops_end_at_the_limits_of_the_counter() {
    assert_eq!(rounds("i32", "2147483640..n step 4", i32::MAX), 2);
    assert_eq!(rounds("i32", "2147483646..n", i32::MAX), 1);
    assert_eq!(rounds("u32", "4294967290..n step 4", u32::MAX), 2);
    assert_eq!(rounds("i32", "n..0 step 2147483647", i32::MIN), 2);
    assert_eq!(rounds("u32", "0..n step 2147483647", u32::MAX), 3);
}

#[test]
fn the_end_of_a_range_is_read_once() {
    let body = "
        count: i32 = 0
        loop l: i in 0..n:
            n = add n, 1
            count = add count, 1
        end_loop
        ret count";
    assert_eq!(run::<i32, i32>("(n: i32) -> i32", body, 5), 5);
}

#[test]
fn branches_leave_the_named_loop() {
    let body = "
        count: i32 = 0
        loop outer: i in 0..10:
            loop inner: j in 0..10:
                if eq j, 3:
                    br inner
                end_if
                br_if eq i, n, outer
                count = add count, 1
            end_loop
        end_loop
        ret count";
    assert_eq!(run::<i32, i32>("(n: i32) -> i32", body, 2), 6);
}

#[test]
fn host_functions_and_globals_keep_their_numbers() {
    let source = "
        import daw.scale(x: f32, by: f32) -> f32
        global unused: i32 = 7
        export global gain: f32 = 2.0

        fn double(x: f32) -> f32:
            y = add x, x
            ret y
        end_fn

        export fn test(x: f32) -> f32:
            y = call double(x)
            y = call daw.scale(y, gain)
            call double(y)
            ret y
        end_fn";

    let engine = engine(false);
    let mut linker = Linker::new(&engine);
    linker
        .func_wrap("daw", "scale", |x: f32, by: f32| x * by)
        .unwrap();
    let mut program = Program::with_linker(&to_wasm(source, 1024), &linker);
    assert_eq!(program.call::<f32, f32>("test", 1.5), 6.0);

    let gain = program
        .instance
        .get_global(&mut program.store, "gain")
        .unwrap();
    gain.set(&mut program.store, 3.0_f32.into()).unwrap();
    assert_eq!(program.call::<f32, f32>("test", 1.5), 9.0);
}

#[test]
fn a_trap_stops_only_the_call() {
    let source = "export fn test(a: i32) -> i32:\nif lt a, 0:\ntrap\nend_if\nret a\nend_fn";
    let mut program = Program::new(source, 1024);
    let test = program.function::<i32, i32>("test");

    assert!(test.call(&mut program.store, -1).is_err());
    assert_eq!(test.call(&mut program.store, 1).unwrap(), 1);
}

#[test]
fn the_same_source_gives_the_same_bytes() {
    let wasm = to_wasm(support::delay::SIMD_SOURCE, 1024);
    assert_eq!(wasm, to_wasm(support::delay::SIMD_SOURCE, 1024));
    Module::new(&engine(false), &wasm).unwrap();
}
