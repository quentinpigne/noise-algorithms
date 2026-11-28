//! Fractal (multi-octave) 2D Perlin noise.

use super::{FractalPerlinOptions, PerlinNoise2D};
#[cfg(test)]
use crate::fractal_noise_generator::FractalNoiseGenerator;
use crate::fractal_noise_generator::{FractalOptionsError, OctavePlan};
use crate::octave_sources::OctaveSources;
use crate::sampling::{GridRegion, sample_grid};
use crate::{FractalNoiseGenerator2D, NoiseGenerator2D};

/// Fractal (multi-octave) 2D Perlin noise: stacks octaves of a
/// [`PerlinNoise2D`] source.
///
/// ```
/// use noise_algorithms::perlin_noise::{FractalPerlinNoise2D, FractalPerlinOptions};
///
/// let fractal = FractalPerlinNoise2D::new(&FractalPerlinOptions {
///     seed: 42.into(),
///     frequency: 0.05,
///     ..Default::default()
/// })?;
/// let value = fractal.noise(1.5, 2.5);
/// assert!((-1.0..=1.0).contains(&value));
/// # Ok::<(), noise_algorithms::FractalOptionsError>(())
/// ```
#[derive(Clone, Debug)]
pub struct FractalPerlinNoise2D {
    plan: OctavePlan,
    /// The source of each octave: one shared, or one each when independent.
    sources: OctaveSources<PerlinNoise2D>,
}

impl FractalPerlinNoise2D {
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
            PerlinNoise2D::new,
        );
        Ok(Self { plan, sources })
    }

    /// Sample the stacked octaves at `(x, y)`; the result lies in `[-1, 1]`.
    #[must_use]
    pub fn noise(&self, x: f64, y: f64) -> f64 {
        let mut value = 0.0;

        match &self.sources {
            // Plain fBm: one source, sampled at every frequency.
            OctaveSources::Shared(source) => {
                for octave in &self.plan.octaves {
                    let weight = octave.weight;
                    if weight != 0.0 {
                        let frequency = octave.frequency;
                        value +=
                            source.noise(x * frequency, y * frequency) * octave.amplitude * weight;
                    }
                }
            }
            // Each octave samples its own source, from its own offset.
            OctaveSources::Independent(sources) => {
                for (octave, at) in self.plan.octaves.iter().zip(sources) {
                    let weight = octave.weight;
                    if weight != 0.0 {
                        let frequency = octave.frequency;
                        value += at
                            .source
                            .noise(x * frequency + at.offset[0], y * frequency + at.offset[1])
                            * octave.amplitude
                            * weight;
                    }
                }
            }
        }

        value / self.plan.amplitude_sum
    }
}

impl Default for FractalPerlinNoise2D {
    /// The generator for the default options: seed `0`, four octaves.
    fn default() -> Self {
        Self::new(&FractalPerlinOptions::default()).expect("the default options are valid")
    }
}

impl NoiseGenerator2D for FractalPerlinNoise2D {
    fn noise(&self, x: f64, y: f64) -> f64 {
        FractalPerlinNoise2D::noise(self, x, y)
    }
}

impl FractalNoiseGenerator2D for FractalPerlinNoise2D {}

#[cfg(test)]
impl FractalNoiseGenerator for FractalPerlinNoise2D {
    fn plan(&self) -> &OctavePlan {
        &self.plan
    }

    /// Bridges the generic engine to the source's signature. A shared source is
    /// sampled as is, so plain fBm keeps its exact bits.
    fn sample(&self, coords: &[f64], octave: usize) -> f64 {
        match &self.sources {
            OctaveSources::Shared(source) => source.noise(coords[0], coords[1]),
            OctaveSources::Independent(sources) => {
                let at = &sources[octave];
                at.source
                    .noise(coords[0] + at.offset[0], coords[1] + at.offset[1])
            }
        }
    }
}

/// One-shot fractal 2D Perlin noise at `(x, y)`, in `[-1, 1]`.
///
/// Builds a [`FractalPerlinNoise2D`] per call; build one yourself to sample in
/// a loop.
///
/// # Errors
///
/// When `octaves` and `amplitudes` cannot be honoured — see
/// [`FractalOptionsError`].
pub fn fractal_perlin_2d(
    x: f64,
    y: f64,
    options: &FractalPerlinOptions,
) -> Result<f64, FractalOptionsError> {
    Ok(FractalPerlinNoise2D::new(options)?.noise(x, y))
}

/// One-shot fractal 2D Perlin noise over a regular grid — e.g. an image.
///
/// Builds a [`FractalPerlinNoise2D`] and samples it with
/// [`sample_grid`]: a `height × width` nested `Vec`
/// (`grid[y][x]`), values in `[-1, 1]`.
///
/// # Errors
///
/// When `octaves` and `amplitudes` cannot be honoured — see
/// [`FractalOptionsError`].
pub fn fractal_perlin_grid(
    options: &FractalPerlinOptions,
    region: &GridRegion,
) -> Result<Vec<Vec<f64>>, FractalOptionsError> {
    Ok(sample_grid(&FractalPerlinNoise2D::new(options)?, region))
}
