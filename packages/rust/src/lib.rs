//! A collection of **noise generation algorithms** in pure Rust (no runtime
//! dependencies). Part of the
//! [noise-algorithms](https://github.com/quentinpigne/noise-algorithms) monorepo,
//! which provides idiomatic implementations of the same algorithms across several
//! languages.
//!
//! The crate currently exposes the [`NoiseGenerator1D`], [`NoiseGenerator2D`] and
//! [`NoiseGenerator3D`] traits describing the generator contract; concrete
//! generators (Perlin, and more to come) build on top of them.
//!
//! Every generator samples a single octave of noise in the `[-1, 1]` interval.
//! Stacking octaves (fBm) is a separate concept — the `FractalNoiseGenerator`
//! traits — mirroring the TypeScript and Python packages.

#![forbid(unsafe_code)]

mod noise_generator;
mod utils;

pub use noise_generator::{NoiseGenerator1D, NoiseGenerator2D, NoiseGenerator3D};
