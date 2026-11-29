//! Perlin noise generators.
//!
//! See <https://en.wikipedia.org/wiki/Perlin_noise>.
//!
//! For each dimension, the module provides:
//!
//! - [`PerlinNoise1D`] / [`PerlinNoise2D`] / [`PerlinNoise3D`] — single-octave
//!   generator, to build once and sample many times.
//! - [`perlin_1d`] / [`perlin_2d`] / [`perlin_3d`] — single-octave one-shot
//!   function (a value).
//! - [`perlin_line`] / [`perlin_grid`] / [`perlin_volume`] — single-octave
//!   one-shot over a whole region (a curve, an image, a volume).
//! - [`FractalPerlinNoise1D`] / [`FractalPerlinNoise2D`] /
//!   [`FractalPerlinNoise3D`] — fractal (multi-octave) generator, stacking
//!   octaves of a Perlin source, configured by [`FractalPerlinOptions`].
//! - [`fractal_perlin_1d`] / [`fractal_perlin_2d`] / [`fractal_perlin_3d`] —
//!   fractal one-shot function (a value).
//! - [`fractal_perlin_line`] / [`fractal_perlin_grid`] /
//!   [`fractal_perlin_volume`] — fractal one-shot over a whole region.
//!
//! Every generator returns noise in the `[-1, 1]` interval, and the same seed
//! yields the same field, bit for bit, as the TypeScript and Python packages.
//!
//! ```
//! use noise_algorithms::perlin_noise::{FractalPerlinNoise2D, FractalPerlinOptions, PerlinNoise2D};
//!
//! let single = PerlinNoise2D::new(42);
//! let value = single.noise(1.5, 2.5);
//! assert!((-1.0..=1.0).contains(&value));
//!
//! let options = FractalPerlinOptions::default()
//!     .with_seed("my-world")
//!     .with_frequency(0.05);
//! let fractal = FractalPerlinNoise2D::new(&options)?;
//! let value = fractal.noise(1.5, 2.5);
//! assert!((-1.0..=1.0).contains(&value));
//! # Ok::<(), noise_algorithms::FractalOptionsError>(())
//! ```

mod fractal_perlin_noise_1d;
mod fractal_perlin_noise_2d;
mod fractal_perlin_noise_3d;
#[cfg(test)]
mod octave_agreement;
mod perlin_noise_1d;
mod perlin_noise_2d;
mod perlin_noise_3d;

pub use fractal_perlin_noise_1d::{FractalPerlinNoise1D, fractal_perlin_1d, fractal_perlin_line};
pub use fractal_perlin_noise_2d::{FractalPerlinNoise2D, fractal_perlin_2d, fractal_perlin_grid};
pub use fractal_perlin_noise_3d::{FractalPerlinNoise3D, fractal_perlin_3d, fractal_perlin_volume};
pub use perlin_noise_1d::{PerlinNoise1D, perlin_1d, perlin_line};
pub use perlin_noise_2d::{PerlinNoise2D, perlin_2d, perlin_grid};
pub use perlin_noise_3d::{PerlinNoise3D, perlin_3d, perlin_volume};

use crate::Seed;
use crate::fractal_noise_generator::{FractalOptionsError, OctavePlan};
#[cfg(test)]
use crate::utils::{Permutation, fade, lattice_cell, lerp};

/// Options for fractal Perlin noise: a seed for the source, plus the fractal
/// layering options.
///
/// The fields and their defaults are those of the TypeScript options object
/// and of the Python keyword arguments. Start from [`Default`] and set the
/// ones you need with the `with_*` methods, in any order:
///
/// ```
/// use noise_algorithms::perlin_noise::FractalPerlinOptions;
///
/// let options = FractalPerlinOptions::default().with_seed(42).with_octaves(6);
/// assert_eq!(options.octaves, Some(6));
/// ```
///
/// The fields stay public, to read them or to change one on options you own:
///
/// ```
/// # use noise_algorithms::perlin_noise::FractalPerlinOptions;
/// let mut options = FractalPerlinOptions::default();
/// options.frequency = 0.05;
/// ```
///
/// Nothing is checked until a fractal generator or one-shot is built from the
/// options, which returns a [`FractalOptionsError`] for those it cannot honour.
///
/// # Why no struct literal
///
/// The struct is `#[non_exhaustive]`, so that a new option can arrive in a
/// minor release: without it, adding a field would break every struct literal
/// or pattern that names them all. The price is that it cannot be built with a
/// struct literal outside this crate — not even one completed with
/// `..Default::default()` — hence the `with_*` methods.
///
/// ```compile_fail,E0639
/// use noise_algorithms::perlin_noise::FractalPerlinOptions;
///
/// let options = FractalPerlinOptions { seed: 42.into(), ..Default::default() };
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FractalPerlinOptions {
    /// Seed for the noise field; the same seed yields the same field. Defaults
    /// to `0`.
    pub seed: Seed,
    /// Number of noise layers (octaves) summed together. Defaults to `4`, or to
    /// the length of `amplitudes`, which cannot be given with it.
    pub octaves: Option<usize>,
    /// Frequency multiplier between successive octaves. Defaults to `2`.
    pub lacunarity: f64,
    /// Amplitude multiplier between successive octaves. Defaults to `0.5`.
    pub persistence: f64,
    /// Base frequency applied to the coordinates of the first octave. Defaults
    /// to `0.01`.
    pub frequency: f64,
    /// Weight of each octave, on top of the persistence curve: octave `i`
    /// contributes `amplitudes[i] × persistence^i`. Its length is the number of
    /// octaves, so it cannot be given with `octaves`; a zero skips its octave.
    /// The weights must be finite, and at least one non-zero. Defaults to a
    /// weight of `1` for every octave — plain fBm.
    pub amplitudes: Option<Vec<f64>>,
    /// Give every octave its own permutation and its own coordinate offset,
    /// drawn from the seed, instead of sampling one source at every frequency.
    ///
    /// One shared source repeats its lattice at every octave: at the origin,
    /// and wherever the octaves' lattices line up, they all cross zero
    /// together. Independent octaves decorrelate the layers, which is what a
    /// field meant to be read against thresholds wants. Defaults to `false`.
    pub independent_octaves: bool,
}

impl Default for FractalPerlinOptions {
    fn default() -> Self {
        Self {
            seed: Seed::default(),
            octaves: None,
            lacunarity: 2.0,
            persistence: 0.5,
            frequency: 0.01,
            amplitudes: None,
            independent_octaves: false,
        }
    }
}

impl FractalPerlinOptions {
    /// Set `seed` — any integer or string, see [`Seed`].
    #[must_use]
    pub fn with_seed(mut self, seed: impl Into<Seed>) -> Self {
        self.seed = seed.into();
        self
    }

    /// Set `octaves`, the number of noise layers. It cannot be combined with
    /// `amplitudes`, whose length already sets it.
    #[must_use]
    pub fn with_octaves(mut self, octaves: usize) -> Self {
        self.octaves = Some(octaves);
        self
    }

    /// Set `lacunarity`, the frequency multiplier between successive octaves.
    #[must_use]
    pub fn with_lacunarity(mut self, lacunarity: f64) -> Self {
        self.lacunarity = lacunarity;
        self
    }

    /// Set `persistence`, the amplitude multiplier between successive octaves.
    #[must_use]
    pub fn with_persistence(mut self, persistence: f64) -> Self {
        self.persistence = persistence;
        self
    }

    /// Set `frequency`, the base frequency applied to the first octave.
    #[must_use]
    pub fn with_frequency(mut self, frequency: f64) -> Self {
        self.frequency = frequency;
        self
    }

    /// Set `amplitudes`, the weight of each octave, from a `Vec`, an array or
    /// a slice. Its length is the number of octaves, so it cannot be combined
    /// with `octaves`.
    #[must_use]
    pub fn with_amplitudes(mut self, amplitudes: impl Into<Vec<f64>>) -> Self {
        self.amplitudes = Some(amplitudes.into());
        self
    }

    /// Set `independent_octaves`: give every octave its own permutation and
    /// coordinate offset.
    #[must_use]
    pub fn with_independent_octaves(mut self, independent_octaves: bool) -> Self {
        self.independent_octaves = independent_octaves;
        self
    }

    /// Validate the layering options and lay out their octaves.
    fn plan(&self) -> Result<OctavePlan, FractalOptionsError> {
        OctavePlan::new(
            self.octaves,
            self.amplitudes.as_deref(),
            self.frequency,
            self.lacunarity,
            self.persistence,
        )
    }
}

/// What every Perlin dimension shares: the TypeScript and Python `PerlinNoise`
/// abstract base class, as a crate-private trait.
///
/// The library itself only needs [`Self::NORMALIZATION`] and
/// [`scaled`](Self::scaled), with which every dimension ends its octave. The
/// rest is the **generic engine** — `permutation`, `gradient` and `octave` —
/// compiled for the tests only; see `octave` below.
pub(crate) trait PerlinNoise {
    /// Multiplier that scales a raw octave to the full `[-1, 1]` range. It is
    /// the reciprocal of the gradient set's maximum magnitude, so it is a
    /// property of the dimension-specific gradients — see the empirical
    /// measurement in `docs/PERLIN_NOISE.md`.
    const NORMALIZATION: f64;

    /// Scale a raw octave to `[-1, 1]` and clamp it to the documented contract.
    ///
    /// `clamp` returns its input untouched inside the bounds, negative zero and
    /// `NaN` included — exactly `Math.max(-1, Math.min(1, value))`.
    fn scaled(raw: f64) -> f64 {
        (raw * Self::NORMALIZATION).clamp(-1.0, 1.0)
    }

    /// The seeded permutation table, for the generic engine.
    #[cfg(test)]
    fn permutation(&self) -> &Permutation;

    /// Dot product of the hashed gradient with the corner displacement, one
    /// entry per dimension.
    ///
    /// **Feeds the generic [`octave`](Self::octave) only.** Each dimension's
    /// `noise` unrolls its own octave and inlines this dot product.
    #[cfg(test)]
    fn gradient(hash: usize, displacement: &[f64]) -> f64;

    /// Single octave of N-dimensional Perlin noise at `coords`, one entry per
    /// dimension; the result is in `[-1, 1]`.
    ///
    /// The dimension-agnostic engine: hashing folds the permutation table over
    /// the coordinates, every corner of the surrounding hypercube contributes a
    /// gradient dot product, and the contributions are combined by a pairwise
    /// lerp reduction along each axis.
    ///
    /// **No generator in the crate runs it.** It expresses the algorithm
    /// faithfully and pays for it — coordinates, corner offsets and the
    /// intermediate reductions all travel in `Vec`s. `PerlinNoise{1,2,3}D` each
    /// unroll their own octave in scalars instead. It stays because it is the
    /// **executable specification** the unrolled versions are pinned to — same
    /// operations, same order, same bits; see `octave_agreement` — and the
    /// starting point for a new dimension or gradient set. Nothing else calls
    /// it, so it is compiled for the tests only.
    #[cfg(test)]
    fn octave(&self, coords: &[f64]) -> f64 {
        let permutation = self.permutation();
        let n = coords.len();

        let floors: Vec<f64> = coords.iter().map(|c| c.floor()).collect();
        let cells: Vec<usize> = floors.iter().map(|&f| lattice_cell(f)).collect();
        let fracs: Vec<f64> = coords.iter().zip(&floors).map(|(c, f)| c - f).collect();
        let faded: Vec<f64> = fracs.iter().map(|&f| fade(f)).collect();

        // Noise contribution of every corner of the surrounding hypercube; the
        // corner index encodes its offsets (bit `axis` = offset along `axis`).
        let bit = |corner: usize, axis: usize| (corner >> axis) & 1;
        let mut values: Vec<f64> = Vec::with_capacity(1 << n);
        for corner in 0..1_usize << n {
            let mut h = permutation[(cells[0] + bit(corner, 0)) & 255];
            for (axis, cell) in cells.iter().enumerate().skip(1) {
                h = permutation[h + ((cell + bit(corner, axis)) & 255)];
            }
            h = permutation[h];

            let displacement: Vec<f64> = fracs
                .iter()
                .enumerate()
                .map(|(axis, f)| f - bit(corner, axis) as f64)
                .collect();
            values.push(Self::gradient(h, &displacement));
        }

        // Pairwise lerp reduction along each axis: 2^n -> 2^(n-1) -> ... -> 1.
        for &t in &faded {
            values = values
                .chunks_exact(2)
                .map(|pair| lerp(pair[0], pair[1], t))
                .collect();
        }

        // Raw gradient noise under-fills [-1, 1]; scale by the dimension's
        // factor so it spans the full range, then clamp.
        Self::scaled(values[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_those_of_the_other_packages() {
        let options = FractalPerlinOptions::default();
        assert_eq!(options.seed, Seed::from(0));
        assert_eq!(options.octaves, None);
        assert_eq!(options.lacunarity, 2.0);
        assert_eq!(options.persistence, 0.5);
        assert_eq!(options.frequency, 0.01);
        assert_eq!(options.amplitudes, None);
        assert!(!options.independent_octaves);
    }

    #[test]
    fn each_with_method_sets_its_own_field() {
        let options = FractalPerlinOptions::default()
            .with_seed("my-world")
            .with_octaves(6)
            .with_lacunarity(2.5)
            .with_persistence(0.25)
            .with_frequency(0.05)
            .with_amplitudes([1.0, 2.0])
            .with_independent_octaves(true);
        assert_eq!(
            options,
            FractalPerlinOptions {
                seed: "my-world".into(),
                octaves: Some(6),
                lacunarity: 2.5,
                persistence: 0.25,
                frequency: 0.05,
                amplitudes: Some(vec![1.0, 2.0]),
                independent_octaves: true,
            }
        );
    }

    #[test]
    fn takes_the_amplitudes_from_a_vec_an_array_or_a_slice() {
        let weights = vec![1.0, 0.0, 2.0];
        let expected = Some(weights.clone());
        let options = FractalPerlinOptions::default();
        assert_eq!(
            options
                .clone()
                .with_amplitudes(weights.as_slice())
                .amplitudes,
            expected
        );
        assert_eq!(
            options.clone().with_amplitudes([1.0, 0.0, 2.0]).amplitudes,
            expected
        );
        assert_eq!(options.with_amplitudes(weights).amplitudes, expected);
    }
}
