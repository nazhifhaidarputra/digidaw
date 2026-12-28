//! Gain and level types that carry their scale.
//!
//! A gain can be written in decibels or as a linear factor, and both are plain floats: `0.5`
//! is slightly louder than unity in decibels, but half the amplitude as a factor. [`Db`] and
//! [`Linear`] keep them apart, so mixing them up does not compile:
//!
//! ```compile_fail
//! use karat_audio::level::{Db, Linear};
//!
//! let wrong = Db::new(-6.0_f64) + Linear::new(0.5_f64);
//! ```
//!
//! A sample can only be multiplied by a [`Linear`] gain:
//!
//! ```
//! use karat_audio::level::Db;
//!
//! let sample = 0.8_f64;
//! let quieter = sample * Db::new(-20.0).to_linear();
//!
//! assert!((quieter - 0.08).abs() < 1e-12);
//! ```
//!
//! ```compile_fail
//! use karat_audio::level::Db;
//!
//! let wrong = 0.8_f64 * Db::new(-20.0_f64);
//! ```

use num_traits::Float;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign},
};

/// A gain or level in decibels: 0 dB is unity, +6 dB about twice and -6 dB about half the
/// amplitude.
///
/// Decibels add where linear gains multiply, so two gains in a row are `a + b`.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
pub struct Db<F>(F);

/// A gain or level as an amplitude factor: 1.0 is unity and 0.0 is silence.
///
/// This is the scale samples are multiplied by, so two gains in a row are `a * b`.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
pub struct Linear<F>(F);

/// What both scales share.
macro_rules! gain_scale {
    ($name:ident) => {
        impl<F> $name<F> {
            /// Wraps a number that is already in this scale.
            #[inline]
            pub const fn new(value: F) -> Self {
                Self(value)
            }
        }

        impl<F: Copy> $name<F> {
            /// The plain number, in this scale.
            #[inline]
            pub const fn get(self) -> F {
                self.0
            }
        }

        impl<F: Float> $name<F> {
            /// The larger of two values.
            #[inline]
            pub fn max(self, other: Self) -> Self {
                Self(self.0.max(other.0))
            }

            /// The smaller of two values.
            #[inline]
            pub fn min(self, other: Self) -> Self {
                Self(self.0.min(other.0))
            }

            /// Limits the value to `min..=max`.
            #[inline]
            pub fn clamp(self, min: Self, max: Self) -> Self {
                Self(self.0.max(min.0).min(max.0))
            }

            /// Whether the value is neither infinite nor NaN.
            #[inline]
            pub fn is_finite(self) -> bool {
                self.0.is_finite()
            }
        }

        impl From<$name<f32>> for $name<f64> {
            #[inline]
            fn from(value: $name<f32>) -> Self {
                Self(f64::from(value.0))
            }
        }

        impl $name<f64> {
            /// The same value in single precision.
            #[inline]
            #[allow(
                clippy::as_conversions,
                clippy::cast_possible_truncation,
                reason = "narrowing the precision is the purpose of this method"
            )]
            pub const fn to_f32(self) -> $name<f32> {
                $name(self.0 as f32)
            }
        }
    };
}

gain_scale!(Db);
gain_scale!(Linear);

/// A float a gain can be stored in.
pub trait GainFloat: Float {
    const ZERO: Self;
    const ONE: Self;
    const TEN: Self;
    const TWENTY: Self;
}

impl<F: GainFloat> Db<F> {
    /// No change in level.
    pub const UNITY: Self = Self(F::ZERO);

    /// The amplitude factor of this level.
    #[inline]
    pub fn to_linear(self) -> Linear<F> {
        Linear(F::TEN.powf(self.0 / F::TWENTY))
    }
}

impl<F: GainFloat> Linear<F> {
    /// No change in level.
    pub const UNITY: Self = Self(F::ONE);
    /// No signal.
    pub const SILENCE: Self = Self(F::ZERO);

    /// The level in decibels. Silence, and anything below `floor`, reads as `floor`, because
    /// the logarithm of zero is minus infinity.
    #[inline]
    pub fn to_db(self, floor: Db<F>) -> Db<F> {
        if self.0 > F::ZERO {
            Db(F::TWENTY * self.0.log10()).max(floor)
        } else {
            floor
        }
    }
}

macro_rules! gain_float {
    ($float:ty) => {
        impl GainFloat for $float {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TEN: Self = 10.0;
            const TWENTY: Self = 20.0;
        }

        /// Applies a gain to a sample.
        impl Mul<Linear<$float>> for $float {
            type Output = $float;

            #[inline]
            fn mul(self, gain: Linear<$float>) -> $float {
                self * gain.0
            }
        }

        /// Applies a gain to a sample in place.
        impl MulAssign<Linear<$float>> for $float {
            #[inline]
            fn mul_assign(&mut self, gain: Linear<$float>) {
                *self *= gain.0;
            }
        }
    };
}

gain_float!(f32);
gain_float!(f64);

impl<F: Add<Output = F>> Add for Db<F> {
    type Output = Self;

    #[inline]
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl<F: Sub<Output = F>> Sub for Db<F> {
    type Output = Self;

    #[inline]
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl<F: AddAssign> AddAssign for Db<F> {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
    }
}

impl<F: SubAssign> SubAssign for Db<F> {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.0 -= other.0;
    }
}

impl<F: Neg<Output = F>> Neg for Db<F> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

/// Scales a decibel amount, such as by a compressor's ratio.
impl<F: Mul<Output = F>> Mul<F> for Db<F> {
    type Output = Self;

    #[inline]
    fn mul(self, factor: F) -> Self {
        Self(self.0 * factor)
    }
}

/// Divides a decibel amount, such as a knee into its halves.
impl<F: Div<Output = F>> Div<F> for Db<F> {
    type Output = Self;

    #[inline]
    fn div(self, divisor: F) -> Self {
        Self(self.0 / divisor)
    }
}

/// Combines two gains in a row.
impl<F: Mul<Output = F>> Mul for Linear<F> {
    type Output = Self;

    #[inline]
    fn mul(self, other: Self) -> Self {
        Self(self.0 * other.0)
    }
}

impl<F: MulAssign> MulAssign for Linear<F> {
    #[inline]
    fn mul_assign(&mut self, other: Self) {
        self.0 *= other.0;
    }
}

impl<F: Display> Display for Db<F> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        self.0.fmt(formatter)?;
        formatter.write_str(" dB")
    }
}

impl<F: Display> Display for Linear<F> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        self.0.fmt(formatter)?;
        formatter.write_str("x")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR: Db<f64> = Db::new(-120.0);

    #[test]
    fn decibels_convert_to_amplitude_factors() {
        assert_eq!(Db::<f64>::UNITY.to_linear(), Linear::UNITY);
        assert!((Db::new(-20.0_f64).to_linear().get() - 0.1).abs() < 1e-12);
        assert!((Db::new(6.0206_f32).to_linear().get() - 2.0).abs() < 1e-4);
    }

    #[test]
    fn amplitude_factors_convert_to_decibels() {
        assert_eq!(Linear::<f64>::UNITY.to_db(FLOOR), Db::UNITY);
        assert!((Linear::new(0.5_f64).to_db(FLOOR).get() + 6.0206).abs() < 1e-4);
    }

    #[test]
    fn silence_reads_as_the_floor() {
        assert_eq!(Linear::SILENCE.to_db(FLOOR), FLOOR);
        assert_eq!(Linear::new(1e-9).to_db(FLOOR), FLOOR);
    }

    #[test]
    fn adding_decibels_multiplies_amplitudes() {
        let (first, second) = (Db::new(-3.0_f64), Db::new(-9.0));

        let summed = (first + second).to_linear();
        let multiplied = first.to_linear() * second.to_linear();

        assert!((summed.get() - multiplied.get()).abs() < 1e-12);
    }

    #[test]
    fn values_print_their_scale() {
        assert_eq!(format!("{:.1}", Db::new(-6.0_f32)), "-6.0 dB");
        assert_eq!(format!("{}", Linear::new(0.5_f32)), "0.5x");
        assert_eq!(format!("{:?}", Db::new(-6.0_f32)), "Db(-6.0)");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn values_are_saved_as_plain_numbers() {
        assert_eq!(serde_json::to_string(&Db::new(-6.0_f32)).unwrap(), "-6.0");
        assert_eq!(
            serde_json::from_str::<Linear<f32>>("0.5").unwrap(),
            Linear::new(0.5)
        );
    }
}
