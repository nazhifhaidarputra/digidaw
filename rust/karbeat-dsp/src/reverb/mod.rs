//! Algorithmic reverbs.
//!
//! - [`SchroederReverb`]: four combs and two allpasses, the vintage sound of 1962.
//! - [`FdnReverb`]: a feedback delay network, which makes both the room and the hall reverb.

mod early;
mod fdn;
mod filters;
mod network;
mod schroeder;

pub use fdn::{FdnReverb, ReverbDecay, ReverbLayout, ReverbLevels, ReverbModulation, ReverbSpace};
pub use filters::MAX_DAMPING_HZ;
pub use schroeder::{FeedbackComb, ReverbMix, SchroederAllpass, SchroederReverb};

/// The first prime number from `length` upwards.
///
/// Two delays that share a divisor put some of their echoes on the same sample, which is heard
/// as a ringing tone. Different primes share none.
fn next_prime(length: usize) -> usize {
    let is_prime = |number: &usize| {
        (2..)
            .take_while(|divisor| divisor * divisor <= *number)
            .all(|divisor| !number.is_multiple_of(divisor))
    };

    (length.max(2)..).find(is_prime).unwrap_or(length)
}

#[cfg(test)]
mod tests {
    use super::next_prime;

    #[test]
    fn delay_lengths_share_no_divisors() {
        assert_eq!(next_prime(1_426), 1_427);
        assert_eq!(next_prime(1_427), 1_427);
        assert_eq!(next_prime(0), 2);
    }
}
