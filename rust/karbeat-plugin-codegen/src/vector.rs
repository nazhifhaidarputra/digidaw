//! Instructions for `v4f32`, `v2f64`, and their masks. The checker allows no other vectors.

use karbeat_plugin_ir::{BinaryOp, CompareOp, UnaryOp, Value, ValueType};
use wasm_encoder::InstructionSink;

use crate::function::FunctionGenerator;

/// The sign bit of each lane.
const F32_SIGNS: u128 = 0x8000_0000_8000_0000_8000_0000_8000_0000;
const F64_SIGNS: u128 = 0x8000_0000_0000_0000_8000_0000_0000_0000;

fn is_double(ty: ValueType) -> bool {
    ty == ValueType::V2F64
}

pub(crate) fn unary(sink: &mut InstructionSink<'_>, op: UnaryOp, ty: ValueType) {
    let double = is_double(ty);

    match op {
        UnaryOp::Neg if double => sink.f64x2_neg(),
        UnaryOp::Neg => sink.f32x4_neg(),
        UnaryOp::Abs if double => sink.f64x2_abs(),
        UnaryOp::Abs => sink.f32x4_abs(),
        UnaryOp::Sqrt if double => sink.f64x2_sqrt(),
        UnaryOp::Sqrt => sink.f32x4_sqrt(),
        UnaryOp::Floor if double => sink.f64x2_floor(),
        UnaryOp::Floor => sink.f32x4_floor(),
        UnaryOp::Ceil if double => sink.f64x2_ceil(),
        UnaryOp::Ceil => sink.f32x4_ceil(),
        UnaryOp::Trunc if double => sink.f64x2_trunc(),
        UnaryOp::Trunc => sink.f32x4_trunc(),
        UnaryOp::Round if double => sink.f64x2_nearest(),
        UnaryOp::Round => sink.f32x4_nearest(),
        UnaryOp::Not => sink.v128_not(),
    };
}

pub(crate) fn binary(sink: &mut InstructionSink<'_>, op: BinaryOp, ty: ValueType) {
    let double = is_double(ty);

    match op {
        BinaryOp::Add if double => sink.f64x2_add(),
        BinaryOp::Add => sink.f32x4_add(),
        BinaryOp::Sub if double => sink.f64x2_sub(),
        BinaryOp::Sub => sink.f32x4_sub(),
        BinaryOp::Mul if double => sink.f64x2_mul(),
        BinaryOp::Mul => sink.f32x4_mul(),
        BinaryOp::Div if double => sink.f64x2_div(),
        BinaryOp::Div => sink.f32x4_div(),
        BinaryOp::Min if double => sink.f64x2_min(),
        BinaryOp::Min => sink.f32x4_min(),
        BinaryOp::Max if double => sink.f64x2_max(),
        BinaryOp::Max => sink.f32x4_max(),
        BinaryOp::And => sink.v128_and(),
        BinaryOp::Or => sink.v128_or(),
        BinaryOp::Xor => sink.v128_xor(),
        _ => sink.unreachable(),
    };
}

/// Takes the sign bits from `sign` and all other bits from `magnitude`.
pub(crate) fn copy_sign(
    generator: &mut FunctionGenerator<'_>,
    ty: ValueType,
    magnitude: Value,
    sign: Value,
) {
    let signs = if is_double(ty) { F64_SIGNS } else { F32_SIGNS };

    generator.push(sign);
    generator.push(magnitude);
    generator
        .sink
        .v128_const(signs.cast_signed())
        .v128_bitselect();
}

pub(crate) fn compare(sink: &mut InstructionSink<'_>, op: CompareOp, ty: ValueType) {
    let double = is_double(ty);

    match op {
        CompareOp::Equal if double => sink.f64x2_eq(),
        CompareOp::Equal => sink.f32x4_eq(),
        CompareOp::NotEqual if double => sink.f64x2_ne(),
        CompareOp::NotEqual => sink.f32x4_ne(),
        CompareOp::Less if double => sink.f64x2_lt(),
        CompareOp::Less => sink.f32x4_lt(),
        CompareOp::LessOrEqual if double => sink.f64x2_le(),
        CompareOp::LessOrEqual => sink.f32x4_le(),
        CompareOp::Greater if double => sink.f64x2_gt(),
        CompareOp::Greater => sink.f32x4_gt(),
        CompareOp::GreaterOrEqual if double => sink.f64x2_ge(),
        CompareOp::GreaterOrEqual => sink.f32x4_ge(),
    };
}

pub(crate) fn splat(sink: &mut InstructionSink<'_>, ty: ValueType) {
    if is_double(ty) {
        sink.f64x2_splat();
    } else {
        sink.f32x4_splat();
    }
}

pub(crate) fn extract_lane(sink: &mut InstructionSink<'_>, ty: ValueType, lane: u8) {
    if is_double(ty) {
        sink.f64x2_extract_lane(lane);
    } else {
        sink.f32x4_extract_lane(lane);
    }
}

pub(crate) fn replace_lane(sink: &mut InstructionSink<'_>, ty: ValueType, lane: u8) {
    if is_double(ty) {
        sink.f64x2_replace_lane(lane);
    } else {
        sink.f32x4_replace_lane(lane);
    }
}
