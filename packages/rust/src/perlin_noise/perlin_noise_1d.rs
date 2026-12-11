//! Single-octave 1D Perlin noise.

use std::fmt;

use super::PerlinNoise;
use crate::sampling::{LineRegion, sample_line};
use crate::utils::{Permutation, build_permutation, fade, lattice_cell, lerp};
use crate::{NoiseGenerator1D, Seed};

/// Single-octave 1D Perlin noise.
///
/// The permutation table is built once from the seed, so a generator is cheap
/// to sample repeatedly. For multi-octave (fractal) noise, see
/// [`FractalPerlinNoise1D`](super::FractalPerlinNoise1D).
///
/// ```
/// use noise_algorithms::perlin_noise::PerlinNoise1D;
///
/// let perlin = PerlinNoise1D::new(42);
/// let curve: Vec<f64> = (0..100).map(|i| perlin.noise(f64::from(i) * 0.1)).collect();
/// assert!(curve.iter().all(|v| (-1.0..=1.0).contains(v)));
/// ```
#[derive(Clone)]
pub struct PerlinNoise1D {
    permutation: Permutation,
}

impl PerlinNoise1D {
    /// Build the generator for `seed` — any integer or string, see [`Seed`].
    #[must_use]
    pub fn new(seed: impl Into<Seed>) -> Self {
        Self {
            permutation: build_permutation(seed.into().value()),
        }
    }

    /// Sample a single octave at `x`; the result lies in `[-1, 1]`.
    #[must_use]
    pub fn noise(&self, x: f64) -> f64 {
        let p = &self.permutation;

        let floor_x = x.floor();
        let low_x = x - floor_x;
        let high_x = low_x - 1.0;
        let u = fade(low_x);

        let x0 = lattice_cell(floor_x);
        let x1 = (x0 + 1) & 255;

        // In one dimension the gradient is a sign: the hash keeps or mirrors
        // the displacement.
        let hash0 = p[p[x0]];
        let hash1 = p[p[x1]];
        let low = if hash0 & 1 == 0 { low_x } else { -low_x };
        let high = if hash1 & 1 == 0 { high_x } else { -high_x };

        Self::scaled(lerp(low, high, u))
    }
}

impl Default for PerlinNoise1D {
    /// The generator for seed `0`.
    fn default() -> Self {
        Self::new(0)
    }
}

impl fmt::Debug for PerlinNoise1D {
    /// The permutation table is 512 numbers of noise; it is left out.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PerlinNoise1D").finish_non_exhaustive()
    }
}

impl NoiseGenerator1D for PerlinNoise1D {
    fn noise(&self, x: f64) -> f64 {
        PerlinNoise1D::noise(self, x)
    }
}

impl PerlinNoise for PerlinNoise1D {
    // Raw 1D gradient noise peaks at ±0.5, so ×2 fills [-1, 1].
    const NORMALIZATION: f64 = 2.0;

    #[cfg(test)]
    fn permutation(&self) -> &Permutation {
        &self.permutation
    }

    /// Keeps or mirrors the displacement depending on the hash.
    #[cfg(test)]
    fn gradient(hash: usize, displacement: &[f64]) -> f64 {
        let x = displacement[0];
        if hash & 1 == 0 { x } else { -x }
    }
}

/// One-shot single-octave 1D Perlin noise at `x`, in `[-1, 1]`.
///
/// Builds a [`PerlinNoise1D`] per call; build one yourself to sample in a loop.
#[must_use]
pub fn perlin_1d(x: f64, seed: impl Into<Seed>) -> f64 {
    PerlinNoise1D::new(seed).noise(x)
}

/// One-shot single-octave 1D Perlin noise over a regular interval — e.g. a
/// curve.
///
/// Builds a [`PerlinNoise1D`] and samples it with
/// [`sample_line`]: `region.count` values, each in `[-1, 1]`.
#[must_use]
pub fn perlin_line(seed: impl Into<Seed>, region: &LineRegion) -> Vec<f64> {
    sample_line(&PerlinNoise1D::new(seed), region)
}
