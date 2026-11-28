//! Fractal (fBm) noise: the traits describing its contract, and the engine that
//! stacks octaves.
//!
//! Fractal noise is not a noise algorithm in itself but a *technique* for
//! stacking octaves of a source noise: each octave samples the source at an
//! increasing frequency and decreasing amplitude, and the contributions are
//! summed and normalised back into the `[-1, 1]` interval. This module holds
//! the dimension- and source-agnostic part of it; each algorithm binds a
//! concrete source — see `FractalPerlinNoise{1,2,3}D`.

use std::error::Error;
use std::fmt;

use crate::{NoiseGenerator1D, NoiseGenerator2D, NoiseGenerator3D};

/// A fractal (multi-octave) 1D noise generator.
///
/// Like any noise generator it is sampled at a coordinate; the "fractal" part
/// is how it is built (stacking octaves of a source), not its contract — hence
/// no method of its own.
pub trait FractalNoiseGenerator1D: NoiseGenerator1D {}

/// A fractal (multi-octave) 2D noise generator.
///
/// Like any noise generator it is sampled at a coordinate; the "fractal" part
/// is how it is built (stacking octaves of a source), not its contract — hence
/// no method of its own.
pub trait FractalNoiseGenerator2D: NoiseGenerator2D {}

/// A fractal (multi-octave) 3D noise generator.
///
/// Like any noise generator it is sampled at a coordinate; the "fractal" part
/// is how it is built (stacking octaves of a source), not its contract — hence
/// no method of its own.
pub trait FractalNoiseGenerator3D: NoiseGenerator3D {}

/// Why a fractal generator refused its options.
///
/// The TypeScript package throws a `RangeError` and the Python package raises a
/// `ValueError` for the same cases, with the same messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FractalOptionsError {
    /// `octaves` and `amplitudes` were both given: the length of `amplitudes`
    /// already sets the number of octaves.
    OctavesAndAmplitudes,
    /// `octaves` is zero: there is nothing to stack, and the stacked value
    /// would be divided by zero.
    ///
    /// Specific to this crate: the TypeScript package returns `NaN` for it, and
    /// the Python package raises only once the generator is sampled.
    ZeroOctaves,
    /// `amplitudes` is empty.
    EmptyAmplitudes,
    /// A weight in `amplitudes` is `NaN` or infinite.
    NonFiniteAmplitude,
    /// Every weight in `amplitudes` is zero.
    ZeroAmplitudes,
}

impl fmt::Display for FractalOptionsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OctavesAndAmplitudes => {
                "give octaves or amplitudes, not both: amplitudes sets the number of octaves"
            }
            Self::ZeroOctaves => "octaves must be at least one",
            Self::EmptyAmplitudes => "amplitudes must name at least one octave",
            Self::NonFiniteAmplitude => "amplitudes must be finite numbers",
            Self::ZeroAmplitudes => "amplitudes must have at least one non-zero weight",
        })
    }
}

impl Error for FractalOptionsError {}

/// Number of octaves when neither `octaves` nor `amplitudes` is given.
const DEFAULT_OCTAVES: usize = 4;

/// One layer of a fractal stack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Octave {
    /// How much the octave counts, on top of the persistence curve; zero skips
    /// it.
    pub(crate) weight: f64,
    /// What the coordinates are multiplied by before sampling the source.
    pub(crate) frequency: f64,
    /// `persistence ^ index`, before the weight.
    pub(crate) amplitude: f64,
}

/// The octaves a fractal generator stacks, worked out once in its constructor.
///
/// The frequency and amplitude of each octave, and the sum the stacked value is
/// divided by, do not depend on the coordinates, so the unrolled loops read
/// them instead of recomputing them on every call. They are built with the
/// operations of the generic loop, in its order, so they hold the same bits.
#[derive(Clone, Debug)]
pub(crate) struct OctavePlan {
    pub(crate) octaves: Vec<Octave>,
    /// `Σ amplitude × |weight|` over the octaves whose weight is not zero.
    pub(crate) amplitude_sum: f64,
    /// The settings the plan was built from. The library reads the plan; only
    /// the generic engine recomputes it from these, so they are kept for the
    /// tests only.
    #[cfg(test)]
    pub(crate) frequency: f64,
    #[cfg(test)]
    pub(crate) lacunarity: f64,
    #[cfg(test)]
    pub(crate) persistence: f64,
}

impl OctavePlan {
    /// Validate the fractal options and lay out their octaves.
    pub(crate) fn new(
        octaves: Option<usize>,
        amplitudes: Option<&[f64]>,
        frequency: f64,
        lacunarity: f64,
        persistence: f64,
    ) -> Result<Self, FractalOptionsError> {
        let weights = weights_of(octaves, amplitudes)?;

        let mut plan = Vec::with_capacity(weights.len());
        let mut amplitude = 1.0;
        let mut octave_frequency = frequency;
        let mut amplitude_sum = 0.0;
        for weight in weights {
            plan.push(Octave {
                weight,
                frequency: octave_frequency,
                amplitude,
            });
            if weight != 0.0 {
                amplitude_sum += amplitude * weight.abs();
            }
            amplitude *= persistence;
            octave_frequency *= lacunarity;
        }

        Ok(Self {
            octaves: plan,
            amplitude_sum,
            #[cfg(test)]
            frequency,
            #[cfg(test)]
            lacunarity,
            #[cfg(test)]
            persistence,
        })
    }

    /// Number of octaves, zero-weighted ones included.
    pub(crate) fn len(&self) -> usize {
        self.octaves.len()
    }
}

/// The octave weights the options ask for.
///
/// A weight of `1` is exact in floating point, so plain fBm computes the same
/// bits with or without this step.
fn weights_of(
    octaves: Option<usize>,
    amplitudes: Option<&[f64]>,
) -> Result<Vec<f64>, FractalOptionsError> {
    let Some(amplitudes) = amplitudes else {
        return match octaves.unwrap_or(DEFAULT_OCTAVES) {
            0 => Err(FractalOptionsError::ZeroOctaves),
            count => Ok(vec![1.0; count]),
        };
    };

    if octaves.is_some() {
        return Err(FractalOptionsError::OctavesAndAmplitudes);
    }
    if amplitudes.is_empty() {
        return Err(FractalOptionsError::EmptyAmplitudes);
    }
    if !amplitudes.iter().all(|weight| weight.is_finite()) {
        return Err(FractalOptionsError::NonFiniteAmplitude);
    }
    if amplitudes.iter().all(|&weight| weight == 0.0) {
        return Err(FractalOptionsError::ZeroAmplitudes);
    }
    Ok(amplitudes.to_vec())
}

/// The dimension- and source-agnostic fBm engine: what the TypeScript and
/// Python `FractalNoiseGenerator` base classes call `fractal`.
///
/// **No generator in the crate runs it.** Passing coordinates as a slice means
/// a fresh `Vec` per octave; `FractalPerlinNoise{1,2,3}D` each write their own
/// loop over the precomputed [`OctavePlan`] instead. The engine stays as the
/// executable specification those loops are tested against — same operations,
/// same order, same bits — and as the starting point for a new dimension or a
/// new source. Nothing else calls it, so it is compiled for the tests only.
#[cfg(test)]
pub(crate) trait FractalNoiseGenerator {
    /// The weights and settings to stack.
    fn plan(&self) -> &OctavePlan;

    /// Sample the source of `octave` at `coords`, already scaled by the
    /// octave's frequency. With independent octaves, `octave` selects the
    /// source and its offset.
    fn sample(&self, coords: &[f64], octave: usize) -> f64;

    /// Sum the octaves of the source at `coords`; the result is in `[-1, 1]`.
    fn fractal(&self, coords: &[f64]) -> f64 {
        let plan = self.plan();
        let mut value = 0.0;
        let mut max_value = 0.0;

        let mut amplitude = 1.0;
        let mut frequency = plan.frequency;

        for (index, octave) in plan.octaves.iter().enumerate() {
            let weight = octave.weight;
            if weight != 0.0 {
                let scaled: Vec<f64> = coords.iter().map(|c| c * frequency).collect();
                value += self.sample(&scaled, index) * amplitude * weight;
                max_value += amplitude * weight.abs();
            }
            amplitude *= plan.persistence;
            frequency *= plan.lacunarity;
        }

        value / max_value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(octaves: Option<usize>, amplitudes: Option<&[f64]>) -> OctavePlan {
        OctavePlan::new(octaves, amplitudes, 0.01, 2.0, 0.5).unwrap()
    }

    #[test]
    fn defaults_to_four_unit_weights() {
        let plan = plan(None, None);
        assert_eq!(plan.len(), 4);
        assert!(plan.octaves.iter().all(|octave| octave.weight == 1.0));
    }

    #[test]
    fn lays_out_the_persistence_and_lacunarity_curves() {
        let plan = plan(Some(3), None);
        let frequencies: Vec<f64> = plan.octaves.iter().map(|o| o.frequency).collect();
        let amplitudes: Vec<f64> = plan.octaves.iter().map(|o| o.amplitude).collect();
        assert_eq!(frequencies, [0.01, 0.02, 0.04]);
        assert_eq!(amplitudes, [1.0, 0.5, 0.25]);
        assert_eq!(plan.amplitude_sum, 1.75);
    }

    #[test]
    fn zero_weights_stay_in_the_plan_but_out_of_the_sum() {
        // The octave keeps its index — an independent source is still drawn for
        // it — but contributes nothing to the divisor.
        let plan = plan(None, Some(&[1.0, 0.0, -2.0]));
        assert_eq!(plan.len(), 3);
        assert_eq!(plan.amplitude_sum, 1.0 + 0.25 * 2.0);
    }

    #[test]
    fn refuses_the_options_it_cannot_honour() {
        let refused =
            |octaves, amplitudes| OctavePlan::new(octaves, amplitudes, 0.01, 2.0, 0.5).unwrap_err();
        use FractalOptionsError::*;
        assert_eq!(
            refused(Some(2), Some(&[1.0, 1.0][..])),
            OctavesAndAmplitudes
        );
        assert_eq!(refused(Some(0), None), ZeroOctaves);
        assert_eq!(refused(None, Some(&[][..])), EmptyAmplitudes);
        assert_eq!(
            refused(None, Some(&[1.0, f64::NAN][..])),
            NonFiniteAmplitude
        );
        assert_eq!(
            refused(None, Some(&[1.0, f64::INFINITY][..])),
            NonFiniteAmplitude
        );
        assert_eq!(refused(None, Some(&[0.0, -0.0][..])), ZeroAmplitudes);
    }

    #[test]
    fn errors_carry_the_messages_of_the_other_packages() {
        assert_eq!(
            FractalOptionsError::OctavesAndAmplitudes.to_string(),
            "give octaves or amplitudes, not both: amplitudes sets the number of octaves"
        );
        assert_eq!(
            FractalOptionsError::ZeroAmplitudes.to_string(),
            "amplitudes must have at least one non-zero weight"
        );
    }
}
