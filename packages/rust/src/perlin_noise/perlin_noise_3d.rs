//! Single-octave 3D Perlin noise.

use std::f64::consts::SQRT_2;
use std::fmt;

use super::PerlinNoise;
use crate::sampling::{VolumeRegion, sample_volume};
use crate::utils::{Permutation, UNIT, build_permutation, fade, lattice_cell, lerp};
use crate::{NoiseGenerator3D, Seed};

/// Ken Perlin's improved-noise gradient set: the 12 cube-edge midpoints plus 4
/// balanced duplicates (indices 12-15), so a power-of-2 mask `hash & 15`
/// selects uniformly with no modulo bias.
///
/// As in 2D, a Rust array of arrays is already contiguous, so the flattened
/// copy the TypeScript package keeps is not needed.
const VECTORS: [[f64; 3]; 16] = [
    [UNIT, UNIT, 0.0],
    [-UNIT, UNIT, 0.0],
    [UNIT, -UNIT, 0.0],
    [-UNIT, -UNIT, 0.0],
    [UNIT, 0.0, UNIT],
    [-UNIT, 0.0, UNIT],
    [UNIT, 0.0, -UNIT],
    [-UNIT, 0.0, -UNIT],
    [0.0, UNIT, UNIT],
    [0.0, -UNIT, UNIT],
    [0.0, UNIT, -UNIT],
    [0.0, -UNIT, -UNIT],
    [UNIT, UNIT, 0.0],
    [0.0, -UNIT, UNIT],
    [-UNIT, UNIT, 0.0],
    [0.0, -UNIT, -UNIT],
];

/// Dot product of the hashed gradient with the corner displacement.
#[inline]
fn gradient(hash: usize, x: f64, y: f64, z: f64) -> f64 {
    let [gx, gy, gz] = VECTORS[hash & 15];
    x * gx + y * gy + z * gz
}

/// Single-octave 3D Perlin noise.
///
/// The permutation table is built once from the seed, so a generator is cheap
/// to sample repeatedly. For multi-octave (fractal) noise, see
/// [`FractalPerlinNoise3D`](super::FractalPerlinNoise3D).
///
/// ```
/// use noise_algorithms::perlin_noise::PerlinNoise3D;
///
/// let perlin = PerlinNoise3D::new(42);
/// let value = perlin.noise(1.5, 2.5, 3.5);
/// assert!((-1.0..=1.0).contains(&value));
/// ```
#[derive(Clone)]
pub struct PerlinNoise3D {
    permutation: Permutation,
}

impl PerlinNoise3D {
    /// Build the generator for `seed` — any integer or string, see [`Seed`].
    #[must_use]
    pub fn new(seed: impl Into<Seed>) -> Self {
        Self {
            permutation: build_permutation(seed.into().value()),
        }
    }

    /// Sample a single octave at `(x, y, z)`; the result lies in `[-1, 1]`.
    #[must_use]
    pub fn noise(&self, x: f64, y: f64, z: f64) -> f64 {
        let p = &self.permutation;

        let floor_x = x.floor();
        let floor_y = y.floor();
        let floor_z = z.floor();

        // Displacements from the low corner, and from the high one a unit away.
        let low_x = x - floor_x;
        let low_y = y - floor_y;
        let low_z = z - floor_z;
        let high_x = low_x - 1.0;
        let high_y = low_y - 1.0;
        let high_z = low_z - 1.0;

        let u = fade(low_x);
        let v = fade(low_y);
        let w = fade(low_z);

        let x0 = lattice_cell(floor_x);
        let y0 = lattice_cell(floor_y);
        let z0 = lattice_cell(floor_z);
        let x1 = (x0 + 1) & 255;
        let y1 = (y0 + 1) & 255;
        let z1 = (z0 + 1) & 255;

        // The permutation folds one axis at a time, so the prefixes are shared:
        // eight corners cost twelve lookups here instead of thirty-two.
        let px0 = p[x0];
        let px1 = p[x1];
        let px0y0 = p[px0 + y0];
        let px0y1 = p[px0 + y1];
        let px1y0 = p[px1 + y0];
        let px1y1 = p[px1 + y1];

        // Interpolate along x, then y, then z — the reduction order of the
        // generic engine, kept so the arithmetic is identical.
        let xy00 = lerp(
            gradient(p[p[px0y0 + z0]], low_x, low_y, low_z),
            gradient(p[p[px1y0 + z0]], high_x, low_y, low_z),
            u,
        );
        let xy10 = lerp(
            gradient(p[p[px0y1 + z0]], low_x, high_y, low_z),
            gradient(p[p[px1y1 + z0]], high_x, high_y, low_z),
            u,
        );
        let xy01 = lerp(
            gradient(p[p[px0y0 + z1]], low_x, low_y, high_z),
            gradient(p[p[px1y0 + z1]], high_x, low_y, high_z),
            u,
        );
        let xy11 = lerp(
            gradient(p[p[px0y1 + z1]], low_x, high_y, high_z),
            gradient(p[p[px1y1 + z1]], high_x, high_y, high_z),
            u,
        );

        Self::scaled(lerp(lerp(xy00, xy10, v), lerp(xy01, xy11, v), w))
    }
}

impl Default for PerlinNoise3D {
    /// The generator for seed `0`.
    fn default() -> Self {
        Self::new(0)
    }
}

impl fmt::Debug for PerlinNoise3D {
    /// The permutation table is 512 numbers of noise; it is left out.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PerlinNoise3D").finish_non_exhaustive()
    }
}

impl NoiseGenerator3D for PerlinNoise3D {
    fn noise(&self, x: f64, y: f64, z: f64) -> f64 {
        PerlinNoise3D::noise(self, x, y, z)
    }
}

impl PerlinNoise for PerlinNoise3D {
    // The gradients each have a zero component, so 3D noise peaks at ±√2/2
    // (not ±√3/2); ×√2 fills [-1, 1].
    const NORMALIZATION: f64 = SQRT_2;

    #[cfg(test)]
    fn permutation(&self) -> &Permutation {
        &self.permutation
    }

    #[cfg(test)]
    fn gradient(hash: usize, displacement: &[f64]) -> f64 {
        let vector = VECTORS[hash & 15];
        displacement[0] * vector[0] + displacement[1] * vector[1] + displacement[2] * vector[2]
    }
}

/// One-shot single-octave 3D Perlin noise at `(x, y, z)`, in `[-1, 1]`.
///
/// Builds a [`PerlinNoise3D`] per call; build one yourself to sample in a loop.
#[must_use]
pub fn perlin_3d(x: f64, y: f64, z: f64, seed: impl Into<Seed>) -> f64 {
    PerlinNoise3D::new(seed).noise(x, y, z)
}

/// One-shot single-octave 3D Perlin noise over a regular volume.
///
/// Builds a [`PerlinNoise3D`] and samples it with
/// [`sample_volume`]: a `depth × height × width` nested
/// `Vec` (`volume[z][y][x]`), values in `[-1, 1]`.
#[must_use]
pub fn perlin_volume(seed: impl Into<Seed>, region: &VolumeRegion) -> Vec<Vec<Vec<f64>>> {
    sample_volume(&PerlinNoise3D::new(seed), region)
}
