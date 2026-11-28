//! Fractal (multi-octave) 1D Perlin noise.

use super::{FractalPerlinOptions, PerlinNoise1D};
#[cfg(test)]
use crate::fractal_noise_generator::FractalNoiseGenerator;
use crate::fractal_noise_generator::{FractalOptionsError, OctavePlan};
use crate::octave_sources::OctaveSources;
use crate::sampling::{LineRegion, sample_line};
use crate::{FractalNoiseGenerator1D, NoiseGenerator1D};

/// Fractal (multi-octave) 1D Perlin noise: stacks octaves of a
/// [`PerlinNoise1D`] source.
///
/// ```
/// use noise_algorithms::perlin_noise::{FractalPerlinNoise1D, FractalPerlinOptions};
///
/// let fractal = FractalPerlinNoise1D::new(&FractalPerlinOptions {
///     seed: 42.into(),
///     frequency: 0.05,
///     ..Default::default()
/// })?;
/// let value = fractal.noise(1.5);
/// assert!((-1.0..=1.0).contains(&value));
/// # Ok::<(), noise_algorithms::FractalOptionsError>(())
/// ```
#[derive(Clone, Debug)]
pub struct FractalPerlinNoise1D {
    plan: OctavePlan,
    /// The source of each octave: one shared, or one each when independent.
    sources: OctaveSources<PerlinNoise1D>,
}

impl FractalPerlinNoise1D {
    /// Build the generator `options` describe.
    ///
    /// # Errors
    ///
    /// When `octaves` and `amplitudes` cannot be honoured — see
    /// [`FractalOptionsError`].
    pub fn new(options: &FractalPerlinOptions) -> Result<Self, FractalOptionsError> {
        let plan = options.plan()?;
        let sources = OctaveSources::new(
            options.seed,
            plan.len(),
            options.independent_octaves,
            PerlinNoise1D::new,
        );
        Ok(Self { plan, sources })
    }

    /// Sample the stacked octaves at `x`; the result lies in `[-1, 1]`.
    #[must_use]
    pub fn noise(&self, x: f64) -> f64 {
        let mut value = 0.0;

        match &self.sources {
            // Plain fBm: one source, sampled at every frequency.
            OctaveSources::Shared(source) => {
                for octave in &self.plan.octaves {
                    let weight = octave.weight;
                    if weight != 0.0 {
                        let frequency = octave.frequency;
                        value += source.noise(x * frequency) * octave.amplitude * weight;
                    }
                }
            }
            // Each octave samples its own source, from its own offset.
            OctaveSources::Independent(sources) => {
                for (octave, at) in self.plan.octaves.iter().zip(sources) {
                    let weight = octave.weight;
                    if weight != 0.0 {
                        let frequency = octave.frequency;
                        value += at.source.noise(x * frequency + at.offset[0])
                            * octave.amplitude
                            * weight;
                    }
                }
            }
        }

        value / self.plan.amplitude_sum
    }
}

impl Default for FractalPerlinNoise1D {
    /// The generator for the default options: seed `0`, four octaves.
    fn default() -> Self {
        Self::new(&FractalPerlinOptions::default()).expect("the default options are valid")
    }
}

impl NoiseGenerator1D for FractalPerlinNoise1D {
    fn noise(&self, x: f64) -> f64 {
        FractalPerlinNoise1D::noise(self, x)
    }
}

impl FractalNoiseGenerator1D for FractalPerlinNoise1D {}

#[cfg(test)]
impl FractalNoiseGenerator for FractalPerlinNoise1D {
    fn plan(&self) -> &OctavePlan {
        &self.plan
    }

    /// Bridges the generic engine to the source's signature. A shared source is
    /// sampled as is, so plain fBm keeps its exact bits.
    fn sample(&self, coords: &[f64], octave: usize) -> f64 {
        match &self.sources {
            OctaveSources::Shared(source) => source.noise(coords[0]),
            OctaveSources::Independent(sources) => {
                let at = &sources[octave];
                at.source.noise(coords[0] + at.offset[0])
            }
        }
    }
}

/// One-shot fractal 1D Perlin noise at `x`, in `[-1, 1]`.
///
/// Builds a [`FractalPerlinNoise1D`] per call; build one yourself to sample in
/// a loop.
///
/// # Errors
///
/// When `octaves` and `amplitudes` cannot be honoured — see
/// [`FractalOptionsError`].
pub fn fractal_perlin_1d(
    x: f64,
    options: &FractalPerlinOptions,
) -> Result<f64, FractalOptionsError> {
    Ok(FractalPerlinNoise1D::new(options)?.noise(x))
}

/// One-shot fractal 1D Perlin noise over a regular interval — e.g. a curve.
///
/// Builds a [`FractalPerlinNoise1D`] and samples it with
/// [`sample_line`]: `region.count` values, each in
/// `[-1, 1]`.
///
/// # Errors
///
/// When `octaves` and `amplitudes` cannot be honoured — see
/// [`FractalOptionsError`].
pub fn fractal_perlin_line(
    options: &FractalPerlinOptions,
    region: &LineRegion,
) -> Result<Vec<f64>, FractalOptionsError> {
    Ok(sample_line(&FractalPerlinNoise1D::new(options)?, region))
}
