//! Single-octave 2D Perlin noise.

use std::f64::consts::SQRT_2;
use std::fmt;

use super::PerlinNoise;
use crate::sampling::{GridRegion, sample_grid};
use crate::utils::{Permutation, UNIT, build_permutation, fade, lattice_cell, lerp};
use crate::{NoiseGenerator2D, Seed};

/// The 8 gradient vectors: the four diagonals, then the four axes.
///
/// The TypeScript package flattens this table into a `Float64Array` for speed,
/// since a JavaScript array of arrays is an array of pointers. A Rust
/// `[[f64; 2]; 8]` is already 16 contiguous `f64`s, so it needs no flattening.
const VECTORS: [[f64; 2]; 8] = [
    [UNIT, UNIT],
    [-UNIT, UNIT],
    [UNIT, -UNIT],
    [-UNIT, -UNIT],
    [0.0, 1.0],
    [0.0, -1.0],
    [1.0, 0.0],
    [-1.0, 0.0],
];

/// Dot product of the hashed gradient with the corner displacement.
#[inline]
fn gradient(hash: usize, x: f64, y: f64) -> f64 {
    let [gx, gy] = VECTORS[hash & 7];
    x * gx + y * gy
}

/// Single-octave 2D Perlin noise.
///
/// The permutation table is built once from the seed, so a generator is cheap
/// to sample repeatedly. For multi-octave (fractal) noise, see
/// [`FractalPerlinNoise2D`](super::FractalPerlinNoise2D).
///
/// ```
/// use noise_algorithms::perlin_noise::PerlinNoise2D;
///
/// let perlin = PerlinNoise2D::new("my-world");
/// let value = perlin.noise(1.5, 2.5);
/// assert!((-1.0..=1.0).contains(&value));
/// ```
#[derive(Clone)]
pub struct PerlinNoise2D {
    permutation: Permutation,
}

impl PerlinNoise2D {
    /// Build the generator for `seed` — any integer or string, see [`Seed`].
    #[must_use]
    pub fn new(seed: impl Into<Seed>) -> Self {
        Self {
            permutation: build_permutation(seed.into().value()),
        }
    }

    /// Sample a single octave at `(x, y)`; the result lies in `[-1, 1]`.
    #[must_use]
    pub fn noise(&self, x: f64, y: f64) -> f64 {
        let p = &self.permutation;

        let floor_x = x.floor();
        let floor_y = y.floor();

        let low_x = x - floor_x;
        let low_y = y - floor_y;
        let high_x = low_x - 1.0;
        let high_y = low_y - 1.0;

        let u = fade(low_x);
        let v = fade(low_y);

        let x0 = lattice_cell(floor_x);
        let y0 = lattice_cell(floor_y);
        let x1 = (x0 + 1) & 255;
        let y1 = (y0 + 1) & 255;

        let px0 = p[x0];
        let px1 = p[x1];

        // Interpolate along x, then y — the reduction order of the generic
        // engine.
        let y0_row = lerp(
            gradient(p[p[px0 + y0]], low_x, low_y),
            gradient(p[p[px1 + y0]], high_x, low_y),
            u,
        );
        let y1_row = lerp(
            gradient(p[p[px0 + y1]], low_x, high_y),
            gradient(p[p[px1 + y1]], high_x, high_y),
            u,
        );

        Self::scaled(lerp(y0_row, y1_row, v))
    }
}

impl Default for PerlinNoise2D {
    /// The generator for seed `0`.
    fn default() -> Self {
        Self::new(0)
    }
}

impl fmt::Debug for PerlinNoise2D {
    /// The permutation table is 512 numbers of noise; it is left out.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PerlinNoise2D").finish_non_exhaustive()
    }
}

impl NoiseGenerator2D for PerlinNoise2D {
    fn noise(&self, x: f64, y: f64) -> f64 {
        PerlinNoise2D::noise(self, x, y)
    }
}

impl PerlinNoise for PerlinNoise2D {
    // Raw 2D gradient noise peaks at ±√2/2, so ×√2 fills [-1, 1]. The std
    // constant is the very f64 `Math.sqrt(2)` gives — see `utils::constants`.
    const NORMALIZATION: f64 = SQRT_2;

    #[cfg(test)]
    fn permutation(&self) -> &Permutation {
        &self.permutation
    }

    #[cfg(test)]
    fn gradient(hash: usize, displacement: &[f64]) -> f64 {
        let vector = VECTORS[hash & 7];
        displacement[0] * vector[0] + displacement[1] * vector[1]
    }
}

/// One-shot single-octave 2D Perlin noise at `(x, y)`, in `[-1, 1]`.
///
/// Builds a [`PerlinNoise2D`] per call; build one yourself to sample in a loop.
#[must_use]
pub fn perlin_2d(x: f64, y: f64, seed: impl Into<Seed>) -> f64 {
    PerlinNoise2D::new(seed).noise(x, y)
}

/// One-shot single-octave 2D Perlin noise over a regular grid — e.g. an image.
///
/// Builds a [`PerlinNoise2D`] and samples it with
/// [`sample_grid`]: a `height × width` nested `Vec`
/// (`grid[y][x]`), values in `[-1, 1]`.
#[must_use]
pub fn perlin_grid(seed: impl Into<Seed>, region: &GridRegion) -> Vec<Vec<f64>> {
    sample_grid(&PerlinNoise2D::new(seed), region)
}
