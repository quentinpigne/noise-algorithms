//! The seed, and the traits describing the noise generators' contract.
//!
//! The traits mirror the TypeScript `NoiseGenerator{1,2,3}D` interfaces and the
//! Python `NoiseGenerator{1,2,3}D` protocols: any type exposing a matching
//! `noise` method satisfies the trait, so user code can be written against the
//! trait rather than a concrete generator.
//!
//! The TypeScript and Python packages also have an abstract `NoiseGenerator`
//! base class, which holds the seed. Rust has no inheritance; what that class
//! carries — the seed, and how an integer or a string becomes one — is [`Seed`].

use crate::utils::fnv1a32;

/// The seed selecting a noise field: the same seed yields the same field — here,
/// and in the TypeScript and Python packages alike.
///
/// Generators take `impl Into<Seed>`, so any integer or string will do:
///
/// ```
/// use noise_algorithms::Seed;
/// use noise_algorithms::perlin_noise::PerlinNoise2D;
///
/// let numbered = PerlinNoise2D::new(42);
/// let named = PerlinNoise2D::new("my-world");
///
/// // A string is hashed to an integer, so the two spellings are the same seed.
/// assert_eq!(Seed::from("my-world"), Seed::from(1_212_557_670_u32));
/// ```
///
/// - **Integers** are taken modulo 2^32, as the other packages do — `>>> 0` in
///   TypeScript, `& 0xFFFFFFFF` in Python — so `-1` is the same seed as
///   `u32::MAX`.
/// - **Strings** are hashed with FNV-1a over their UTF-8 bytes, so named seeds
///   like `"my-world"` work anywhere a number does.
///
/// The default seed is `0`, a valid seed like any other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Seed(u32);

impl Seed {
    /// The 32-bit integer this seed stands for.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

impl From<u32> for Seed {
    fn from(seed: u32) -> Self {
        Self(seed)
    }
}

/// Every other integer type wraps modulo 2^32: `as u32` keeps the low 32 bits
/// of the two's complement, which is exactly what the other packages compute.
macro_rules! seed_from_integers {
    ($($int:ty),*) => {$(
        impl From<$int> for Seed {
            fn from(seed: $int) -> Self {
                Self(seed as u32)
            }
        }
    )*};
}

seed_from_integers!(u8, u16, u64, u128, usize, i8, i16, i32, i64, i128, isize);

impl From<&str> for Seed {
    fn from(seed: &str) -> Self {
        Self(fnv1a32(seed))
    }
}

impl From<String> for Seed {
    fn from(seed: String) -> Self {
        Self::from(seed.as_str())
    }
}

impl From<&String> for Seed {
    fn from(seed: &String) -> Self {
        Self::from(seed.as_str())
    }
}

/// A one-dimensional noise generator.
pub trait NoiseGenerator1D {
    /// Sample the noise field at `x`; the result lies in the `[-1, 1]` interval.
    fn noise(&self, x: f64) -> f64;
}

/// A two-dimensional noise generator.
pub trait NoiseGenerator2D {
    /// Sample the noise field at `(x, y)`; the result lies in the `[-1, 1]` interval.
    fn noise(&self, x: f64, y: f64) -> f64;
}

/// A three-dimensional noise generator.
pub trait NoiseGenerator3D {
    /// Sample the noise field at `(x, y, z)`; the result lies in the `[-1, 1]` interval.
    fn noise(&self, x: f64, y: f64, z: f64) -> f64;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_seed_is_zero() {
        assert_eq!(Seed::default(), Seed::from(0));
    }

    #[test]
    fn integers_wrap_modulo_2_pow_32() {
        // `-1 >>> 0` in TypeScript, `-1 & 0xFFFFFFFF` in Python.
        assert_eq!(Seed::from(-1).value(), u32::MAX);
        assert_eq!(Seed::from(-1_i64).value(), u32::MAX);
        assert_eq!(Seed::from(4_294_967_296_u64 + 7).value(), 7);
        assert_eq!(Seed::from(42_u8).value(), 42);
        assert_eq!(Seed::from(42_usize), Seed::from(42));
    }

    #[test]
    fn strings_are_hashed_with_fnv1a() {
        assert_eq!(Seed::from("hello").value(), 1_335_831_723);
        assert_eq!(Seed::from(String::from("hello")), Seed::from("hello"));
        assert_eq!(Seed::from(&String::from("hello")), Seed::from("hello"));
    }
}
