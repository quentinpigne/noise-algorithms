//! Traits describing the noise generators' contract.
//!
//! These mirror the TypeScript `NoiseGenerator{1,2,3}D` interfaces and the Python
//! `NoiseGenerator{1,2,3}D` protocols: any type exposing a matching `noise` method
//! satisfies the trait, so user code can be written against the trait rather than a
//! concrete generator.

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
