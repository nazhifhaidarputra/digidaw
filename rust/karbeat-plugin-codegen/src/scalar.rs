//! Instructions for single values. Each function expects its operands on the stack, unless it
//! takes them as arguments.

use karbeat_plugin_ir::{BinaryOp, CompareOp, Constant, UnaryOp, Value, ValueType};
use wasm_encoder::InstructionSink;

use crate::function::FunctionGenerator;

/// How a scalar is computed: the WebAssembly type and, for integers, the sign.
#[derive(Clone, Copy)]
enum Number {
    I32,
    U32,
    I64,
    U64,
    F32,
    F64,
}

impl Number {
    /// Addresses and `bool` behave like `u32`.
    fn of(ty: ValueType) -> Self {
        match ty {
            ValueType::I32 => Self::I32,
            ValueType::I64 => Self::I64,
            ValueType::U64 => Self::U64,
            ValueType::F32 => Self::F32,
            ValueType::F64 => Self::F64,
            _ => Self::U32,
        }
    }
}

pub(crate) fn compare(sink: &mut InstructionSink<'_>, op: CompareOp, ty: ValueType) {
    match (op, Number::of(ty)) {
        (CompareOp::Equal, Number::I32 | Number::U32) => sink.i32_eq(),
        (CompareOp::Equal, Number::I64 | Number::U64) => sink.i64_eq(),
        (CompareOp::Equal, Number::F32) => sink.f32_eq(),
        (CompareOp::Equal, Number::F64) => sink.f64_eq(),

        (CompareOp::NotEqual, Number::I32 | Number::U32) => sink.i32_ne(),
        (CompareOp::NotEqual, Number::I64 | Number::U64) => sink.i64_ne(),
        (CompareOp::NotEqual, Number::F32) => sink.f32_ne(),
        (CompareOp::NotEqual, Number::F64) => sink.f64_ne(),

        (CompareOp::Less, Number::I32) => sink.i32_lt_s(),
        (CompareOp::Less, Number::U32) => sink.i32_lt_u(),
        (CompareOp::Less, Number::I64) => sink.i64_lt_s(),
        (CompareOp::Less, Number::U64) => sink.i64_lt_u(),
        (CompareOp::Less, Number::F32) => sink.f32_lt(),
        (CompareOp::Less, Number::F64) => sink.f64_lt(),

        (CompareOp::LessOrEqual, Number::I32) => sink.i32_le_s(),
        (CompareOp::LessOrEqual, Number::U32) => sink.i32_le_u(),
        (CompareOp::LessOrEqual, Number::I64) => sink.i64_le_s(),
        (CompareOp::LessOrEqual, Number::U64) => sink.i64_le_u(),
        (CompareOp::LessOrEqual, Number::F32) => sink.f32_le(),
        (CompareOp::LessOrEqual, Number::F64) => sink.f64_le(),

        (CompareOp::Greater, Number::I32) => sink.i32_gt_s(),
        (CompareOp::Greater, Number::U32) => sink.i32_gt_u(),
        (CompareOp::Greater, Number::I64) => sink.i64_gt_s(),
        (CompareOp::Greater, Number::U64) => sink.i64_gt_u(),
        (CompareOp::Greater, Number::F32) => sink.f32_gt(),
        (CompareOp::Greater, Number::F64) => sink.f64_gt(),

        (CompareOp::GreaterOrEqual, Number::I32) => sink.i32_ge_s(),
        (CompareOp::GreaterOrEqual, Number::U32) => sink.i32_ge_u(),
        (CompareOp::GreaterOrEqual, Number::I64) => sink.i64_ge_s(),
        (CompareOp::GreaterOrEqual, Number::U64) => sink.i64_ge_u(),
        (CompareOp::GreaterOrEqual, Number::F32) => sink.f32_ge(),
        (CompareOp::GreaterOrEqual, Number::F64) => sink.f64_ge(),
    };
}

pub(crate) fn binary(sink: &mut InstructionSink<'_>, op: BinaryOp, ty: ValueType) {
    match Number::of(ty) {
        Number::F32 => f32_binary(sink, op),
        Number::F64 => f64_binary(sink, op),
        Number::I32 => i32_binary(sink, op, true),
        Number::U32 => i32_binary(sink, op, false),
        Number::I64 => i64_binary(sink, op, true),
        Number::U64 => i64_binary(sink, op, false),
    }
}

/// The checker lets only operations with an instruction get this far. Anything else becomes
/// a trap instead of wrong audio.
fn f32_binary(sink: &mut InstructionSink<'_>, op: BinaryOp) {
    match op {
        BinaryOp::Add => sink.f32_add(),
        BinaryOp::Sub => sink.f32_sub(),
        BinaryOp::Mul => sink.f32_mul(),
        BinaryOp::Div => sink.f32_div(),
        BinaryOp::Min => sink.f32_min(),
        BinaryOp::Max => sink.f32_max(),
        BinaryOp::CopySign => sink.f32_copysign(),
        _ => sink.unreachable(),
    };
}

fn f64_binary(sink: &mut InstructionSink<'_>, op: BinaryOp) {
    match op {
        BinaryOp::Add => sink.f64_add(),
        BinaryOp::Sub => sink.f64_sub(),
        BinaryOp::Mul => sink.f64_mul(),
        BinaryOp::Div => sink.f64_div(),
        BinaryOp::Min => sink.f64_min(),
        BinaryOp::Max => sink.f64_max(),
        BinaryOp::CopySign => sink.f64_copysign(),
        _ => sink.unreachable(),
    };
}

fn i32_binary(sink: &mut InstructionSink<'_>, op: BinaryOp, signed: bool) {
    match op {
        BinaryOp::Add => sink.i32_add(),
        BinaryOp::Sub => sink.i32_sub(),
        BinaryOp::Mul => sink.i32_mul(),
        BinaryOp::Div if signed => sink.i32_div_s(),
        BinaryOp::Div => sink.i32_div_u(),
        BinaryOp::Rem if signed => sink.i32_rem_s(),
        BinaryOp::Rem => sink.i32_rem_u(),
        BinaryOp::And => sink.i32_and(),
        BinaryOp::Or => sink.i32_or(),
        BinaryOp::Xor => sink.i32_xor(),
        BinaryOp::Shl => sink.i32_shl(),
        BinaryOp::Shr if signed => sink.i32_shr_s(),
        BinaryOp::Shr => sink.i32_shr_u(),
        BinaryOp::RotateLeft => sink.i32_rotl(),
        BinaryOp::RotateRight => sink.i32_rotr(),
        BinaryOp::Min | BinaryOp::Max | BinaryOp::CopySign => sink.unreachable(),
    };
}

fn i64_binary(sink: &mut InstructionSink<'_>, op: BinaryOp, signed: bool) {
    match op {
        BinaryOp::Add => sink.i64_add(),
        BinaryOp::Sub => sink.i64_sub(),
        BinaryOp::Mul => sink.i64_mul(),
        BinaryOp::Div if signed => sink.i64_div_s(),
        BinaryOp::Div => sink.i64_div_u(),
        BinaryOp::Rem if signed => sink.i64_rem_s(),
        BinaryOp::Rem => sink.i64_rem_u(),
        BinaryOp::And => sink.i64_and(),
        BinaryOp::Or => sink.i64_or(),
        BinaryOp::Xor => sink.i64_xor(),
        BinaryOp::Shl => sink.i64_shl(),
        BinaryOp::Shr if signed => sink.i64_shr_s(),
        BinaryOp::Shr => sink.i64_shr_u(),
        BinaryOp::RotateLeft => sink.i64_rotl(),
        BinaryOp::RotateRight => sink.i64_rotr(),
        BinaryOp::Min | BinaryOp::Max | BinaryOp::CopySign => sink.unreachable(),
    };
}

pub(crate) fn float_unary(sink: &mut InstructionSink<'_>, op: UnaryOp, ty: ValueType) {
    let double = ty == ValueType::F64;

    match op {
        UnaryOp::Neg if double => sink.f64_neg(),
        UnaryOp::Neg => sink.f32_neg(),
        UnaryOp::Abs if double => sink.f64_abs(),
        UnaryOp::Abs => sink.f32_abs(),
        UnaryOp::Sqrt if double => sink.f64_sqrt(),
        UnaryOp::Sqrt => sink.f32_sqrt(),
        UnaryOp::Floor if double => sink.f64_floor(),
        UnaryOp::Floor => sink.f32_floor(),
        UnaryOp::Ceil if double => sink.f64_ceil(),
        UnaryOp::Ceil => sink.f32_ceil(),
        UnaryOp::Trunc if double => sink.f64_trunc(),
        UnaryOp::Trunc => sink.f32_trunc(),
        UnaryOp::Round if double => sink.f64_nearest(),
        UnaryOp::Round => sink.f32_nearest(),
        UnaryOp::Not => sink.unreachable(),
    };
}

// =====================================
// Integer operations without an instruction of their own
// =====================================

/// Zero with the same WebAssembly type as `ty`.
fn zero(ty: ValueType) -> Value {
    Value::Constant(match Number::of(ty) {
        Number::I64 | Number::U64 => Constant::I64(0),
        _ => Constant::I32(0),
    })
}

fn all_ones(ty: ValueType) -> Value {
    Value::Constant(match Number::of(ty) {
        Number::I64 | Number::U64 => Constant::I64(-1),
        _ => Constant::I32(-1),
    })
}

pub(crate) fn integer_unary(
    generator: &mut FunctionGenerator<'_>,
    op: UnaryOp,
    ty: ValueType,
    value: Value,
) {
    match op {
        UnaryOp::Not if ty == ValueType::Bool => {
            generator.push(value);
            generator.sink.i32_eqz();
        }
        UnaryOp::Not => {
            generator.push(value);
            generator.push(all_ones(ty));
            binary(&mut generator.sink, BinaryOp::Xor, ty);
        }
        UnaryOp::Neg => negate(generator, ty, value),
        UnaryOp::Abs => {
            negate(generator, ty, value);
            generator.push(value);
            generator.push(value);
            generator.push(zero(ty));
            compare(&mut generator.sink, CompareOp::Less, ty);
            generator.sink.select();
        }
        _ => {
            generator.sink.unreachable();
        }
    }
}

fn negate(generator: &mut FunctionGenerator<'_>, ty: ValueType, value: Value) {
    generator.push(zero(ty));
    generator.push(value);
    binary(&mut generator.sink, BinaryOp::Sub, ty);
}

/// `left` if it compares to `right` as asked, otherwise `right`.
pub(crate) fn integer_choice(
    generator: &mut FunctionGenerator<'_>,
    keep_left: CompareOp,
    ty: ValueType,
    left: Value,
    right: Value,
) {
    generator.push(left);
    generator.push(right);
    generator.push(left);
    generator.push(right);
    compare(&mut generator.sink, keep_left, ty);
    generator.sink.select();
}

pub(crate) fn integer_clamp(
    generator: &mut FunctionGenerator<'_>,
    ty: ValueType,
    value: Value,
    low: Value,
    high: Value,
) {
    generator.push(low);
    integer_choice(generator, CompareOp::Less, ty, value, high);
    generator.push(value);
    generator.push(low);
    compare(&mut generator.sink, CompareOp::Less, ty);
    generator.sink.select();
}

// =====================================
// Conversions
// =====================================

/// Floating-point numbers that do not fit an integer type become its closest value, and NaN
/// becomes zero. The instructions that trap instead would stop the plugin.
pub(crate) fn cast(sink: &mut InstructionSink<'_>, from: ValueType, to: ValueType) {
    match (Number::of(from), Number::of(to)) {
        (Number::I32 | Number::U32, Number::I32 | Number::U32)
        | (Number::I64 | Number::U64, Number::I64 | Number::U64)
        | (Number::F32, Number::F32)
        | (Number::F64, Number::F64) => sink,

        (Number::I32, Number::I64 | Number::U64) => sink.i64_extend_i32_s(),
        (Number::U32, Number::I64 | Number::U64) => sink.i64_extend_i32_u(),
        (Number::I64 | Number::U64, Number::I32 | Number::U32) => sink.i32_wrap_i64(),

        (Number::I32, Number::F32) => sink.f32_convert_i32_s(),
        (Number::U32, Number::F32) => sink.f32_convert_i32_u(),
        (Number::I64, Number::F32) => sink.f32_convert_i64_s(),
        (Number::U64, Number::F32) => sink.f32_convert_i64_u(),
        (Number::I32, Number::F64) => sink.f64_convert_i32_s(),
        (Number::U32, Number::F64) => sink.f64_convert_i32_u(),
        (Number::I64, Number::F64) => sink.f64_convert_i64_s(),
        (Number::U64, Number::F64) => sink.f64_convert_i64_u(),

        (Number::F32, Number::I32) => sink.i32_trunc_sat_f32_s(),
        (Number::F32, Number::U32) => sink.i32_trunc_sat_f32_u(),
        (Number::F32, Number::I64) => sink.i64_trunc_sat_f32_s(),
        (Number::F32, Number::U64) => sink.i64_trunc_sat_f32_u(),
        (Number::F64, Number::I32) => sink.i32_trunc_sat_f64_s(),
        (Number::F64, Number::U32) => sink.i32_trunc_sat_f64_u(),
        (Number::F64, Number::I64) => sink.i64_trunc_sat_f64_s(),
        (Number::F64, Number::U64) => sink.i64_trunc_sat_f64_u(),

        (Number::F32, Number::F64) => sink.f64_promote_f32(),
        (Number::F64, Number::F32) => sink.f32_demote_f64(),
    };
}

/// Vectors need nothing here, because WebAssembly has a single vector type.
pub(crate) fn bitcast(sink: &mut InstructionSink<'_>, from: ValueType, to: ValueType) {
    match (from, to) {
        (ValueType::F32, ValueType::F32) | (ValueType::F64, ValueType::F64) => {}
        (ValueType::F32, _) => {
            sink.i32_reinterpret_f32();
        }
        (ValueType::F64, _) => {
            sink.i64_reinterpret_f64();
        }
        (_, ValueType::F32) => {
            sink.f32_reinterpret_i32();
        }
        (_, ValueType::F64) => {
            sink.f64_reinterpret_i64();
        }
        _ => {}
    }
}
