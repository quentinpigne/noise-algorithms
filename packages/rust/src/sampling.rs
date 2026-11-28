//! Sample noise generators over a regular region.
//!
//! These helpers turn a per-coordinate noise generator into a sequence of
//! values over an interval (a curve), a grid (an image) or a volume. They
//! depend only on the `NoiseGenerator{1,2,3}D` traits, so they work with any
//! generator — single-octave or fractal, Perlin or a future algorithm, and
//! trait objects too.

use crate::{NoiseGenerator1D, NoiseGenerator2D, NoiseGenerator3D};

/// A regular interval of 1D sample points: `start + i × step`, for `i` in
/// `0..count`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineRegion {
    /// Number of samples to take.
    pub count: usize,
    /// Coordinate of the first sample. Defaults to `0`.
    pub start: f64,
    /// Coordinate stride between successive samples. Defaults to `1`.
    pub step: f64,
}

impl Default for LineRegion {
    /// No sample, from `0`, a unit apart: set `count` and take the rest.
    fn default() -> Self {
        Self {
            count: 0,
            start: 0.0,
            step: 1.0,
        }
    }
}

/// A regular grid of 2D sample points: column `x`, row `y` is sampled at
/// `(start_x + x × step, start_y + y × step)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridRegion {
    /// Number of columns (samples along x).
    pub width: usize,
    /// Number of rows (samples along y).
    pub height: usize,
    /// Coordinate of the first column. Defaults to `0`.
    pub start_x: f64,
    /// Coordinate of the first row. Defaults to `0`.
    pub start_y: f64,
    /// Coordinate stride between successive samples on both axes. Defaults to
    /// `1`.
    pub step: f64,
}

impl Default for GridRegion {
    /// An empty grid at the origin, a unit apart: set `width` and `height` and
    /// take the rest.
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            start_x: 0.0,
            start_y: 0.0,
            step: 1.0,
        }
    }
}

/// A regular volume of 3D sample points: `(x, y, z)` is sampled at
/// `(start_x + x × step, start_y + y × step, start_z + z × step)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeRegion {
    /// Number of samples along x.
    pub width: usize,
    /// Number of samples along y.
    pub height: usize,
    /// Number of samples along z.
    pub depth: usize,
    /// Coordinate of the first sample on x. Defaults to `0`.
    pub start_x: f64,
    /// Coordinate of the first sample on y. Defaults to `0`.
    pub start_y: f64,
    /// Coordinate of the first sample on z. Defaults to `0`.
    pub start_z: f64,
    /// Coordinate stride between successive samples on all axes. Defaults to
    /// `1`.
    pub step: f64,
}

impl Default for VolumeRegion {
    /// An empty volume at the origin, a unit apart: set `width`, `height` and
    /// `depth` and take the rest.
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            depth: 0,
            start_x: 0.0,
            start_y: 0.0,
            start_z: 0.0,
            step: 1.0,
        }
    }
}

/// The coordinate of sample `index` along an axis.
///
/// `index as f64` is exact up to 2^53 samples, which no region reaches.
fn coordinate(start: f64, index: usize, step: f64) -> f64 {
    start + index as f64 * step
}

/// Sample a 1D noise generator over a regular interval — e.g. a curve.
///
/// Returns `region.count` values, each in `[-1, 1]`.
///
/// ```
/// use noise_algorithms::{LineRegion, sample_line};
/// use noise_algorithms::perlin_noise::PerlinNoise1D;
///
/// let curve = sample_line(&PerlinNoise1D::new(42), &LineRegion {
///     count: 100,
///     step: 0.1,
///     ..Default::default()
/// });
/// assert_eq!(curve.len(), 100);
/// ```
#[must_use]
pub fn sample_line(generator: &(impl NoiseGenerator1D + ?Sized), region: &LineRegion) -> Vec<f64> {
    (0..region.count)
        .map(|i| generator.noise(coordinate(region.start, i, region.step)))
        .collect()
}

/// Sample a 2D noise generator over a regular grid — e.g. an image.
///
/// Returns a `height × width` row-major nested `Vec`, indexed as `grid[y][x]`,
/// values in `[-1, 1]`.
///
/// ```
/// use noise_algorithms::{GridRegion, sample_grid};
/// use noise_algorithms::perlin_noise::FractalPerlinNoise2D;
///
/// let image = sample_grid(&FractalPerlinNoise2D::default(), &GridRegion {
///     width: 64,
///     height: 32,
///     ..Default::default()
/// });
/// assert_eq!((image.len(), image[0].len()), (32, 64));
/// ```
#[must_use]
pub fn sample_grid(
    generator: &(impl NoiseGenerator2D + ?Sized),
    region: &GridRegion,
) -> Vec<Vec<f64>> {
    (0..region.height)
        .map(|y| {
            let at_y = coordinate(region.start_y, y, region.step);
            (0..region.width)
                .map(|x| generator.noise(coordinate(region.start_x, x, region.step), at_y))
                .collect()
        })
        .collect()
}

/// Sample a 3D noise generator over a regular volume.
///
/// Returns a `depth × height × width` row-major nested `Vec`, indexed as
/// `volume[z][y][x]`, values in `[-1, 1]`.
#[must_use]
pub fn sample_volume(
    generator: &(impl NoiseGenerator3D + ?Sized),
    region: &VolumeRegion,
) -> Vec<Vec<Vec<f64>>> {
    (0..region.depth)
        .map(|z| {
            let at_z = coordinate(region.start_z, z, region.step);
            (0..region.height)
                .map(|y| {
                    let at_y = coordinate(region.start_y, y, region.step);
                    (0..region.width)
                        .map(|x| {
                            generator.noise(coordinate(region.start_x, x, region.step), at_y, at_z)
                        })
                        .collect()
                })
                .collect()
        })
        .collect()
}
