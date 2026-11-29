//! A collection of **noise generation algorithms** in pure Rust (no runtime
//! dependencies). Part of the
//! [noise-algorithms](https://github.com/quentinpigne/noise-algorithms) monorepo,
//! which provides idiomatic implementations of the same algorithms across several
//! languages — and the same seed yields the same field, bit for bit, in every
//! one of them.
//!
//! - [`perlin_noise`] — Perlin noise in 1D, 2D and 3D: single-octave
//!   generators, fractal (fBm) generators, and one-shot functions.
//! - [`NoiseGenerator1D`] / [`NoiseGenerator2D`] / [`NoiseGenerator3D`] — the
//!   contract every generator fulfils: a single value in the `[-1, 1]`
//!   interval per coordinate. [`FractalNoiseGenerator1D`] and its siblings mark
//!   the generators that stack octaves.
//! - [`sample_line`] / [`sample_grid`] / [`sample_volume`] — sample any
//!   generator over a curve, an image or a volume.
//! - [`to_unit_range`] — remap `[-1, 1]` to `[0, 1]`.
//! - [`Seed`] — any integer or string; strings are hashed.
//!
//! ```
//! use noise_algorithms::perlin_noise::{FractalPerlinNoise2D, FractalPerlinOptions};
//! use noise_algorithms::{GridRegion, sample_grid, to_unit_range};
//!
//! let options = FractalPerlinOptions::default()
//!     .with_seed("my-world")
//!     .with_frequency(0.02)
//!     .with_octaves(6);
//! let terrain = FractalPerlinNoise2D::new(&options)?;
//!
//! let heights = sample_grid(&terrain, &GridRegion { width: 256, height: 256, ..Default::default() });
//! let gray = (to_unit_range(heights[10][20]) * 255.0) as u8;
//! # let _ = gray;
//! # Ok::<(), noise_algorithms::FractalOptionsError>(())
//! ```

#![forbid(unsafe_code)]

mod fractal_noise_generator;
mod noise_generator;
mod octave_sources;
mod output_range;
pub mod perlin_noise;
mod sampling;
mod utils;

pub use fractal_noise_generator::{
    FractalNoiseGenerator1D, FractalNoiseGenerator2D, FractalNoiseGenerator3D, FractalOptionsError,
};
pub use noise_generator::{NoiseGenerator1D, NoiseGenerator2D, NoiseGenerator3D, Seed};
pub use output_range::to_unit_range;
pub use sampling::{GridRegion, LineRegion, VolumeRegion, sample_grid, sample_line, sample_volume};

/// Compiles and runs the README's examples as doc tests, so the README cannot
/// drift from the API. Exists for `cargo test` only; it is not part of the
/// crate.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
