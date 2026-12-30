// karbeat_utils::hash

/// Offset for FNV1a hash
pub const FNV_OFFSET: u32 = 2166136261;
const FNV_PRIME: u32 = 16777619;

/// Hash a string from scratch (used by UI or root nodes)
pub const fn hash_str(s: &str) -> u32 {
    hash_str_from(FNV_OFFSET, s)
}

/// Hashes `prefix`, `index`, and a slash, such as `band3/`, without building the text.
#[allow(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::arithmetic_side_effects,
    clippy::integer_division_remainder_used,
    clippy::indexing_slicing,
    reason = "a remainder of ten fits a byte, and the digits of an index fit the array"
)]
pub const fn hash_indexed(state: u32, prefix: &str, mut index: usize) -> u32 {
    let mut digits = [0_u8; 20];
    let mut length = 0;
    loop {
        digits[length] = b'0' + (index % 10) as u8;
        length += 1;
        index /= 10;
        if index == 0 {
            break;
        }
    }

    let mut state = hash_str_from(state, prefix);
    while length > 0 {
        length -= 1;
        state = (state ^ digits[length] as u32).wrapping_mul(FNV_PRIME);
    }
    hash_str_from(state, "/")
}

/// Resume a hash from a previous prefix state
#[allow(
    clippy::as_conversions,
    reason = "widening u8 to u32 is lossless and From is not const-stable"
)]
pub const fn hash_str_from(mut state: u32, s: &str) -> u32 {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        state ^= bytes[i] as u32;
        state = state.wrapping_mul(FNV_PRIME);
        i += 1;
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_indexed_hash_equals_the_hash_of_its_text() {
        for index in [0, 7, 10, 109, usize::MAX] {
            assert_eq!(
                hash_indexed(FNV_OFFSET, "eq/band", index),
                hash_str(&format!("eq/band{index}/"))
            );
        }
    }
}
