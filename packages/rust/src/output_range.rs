//! Remap noise output to a different range.

/// Remap a noise value from the signed range `[-1, 1]` to the unit range
/// `[0, 1]` — handy for grayscale images, textures or heightmaps.
///
/// Noise generators always output `[-1, 1]`; apply this to a value (or map it
/// over a sampled line, grid or volume) when you need `[0, 1]` instead.
///
/// ```
/// use noise_algorithms::to_unit_range;
///
/// assert_eq!(to_unit_range(-1.0), 0.0);
/// assert_eq!(to_unit_range(0.0), 0.5);
/// assert_eq!(to_unit_range(1.0), 1.0);
/// ```
#[must_use]
pub fn to_unit_range(value: f64) -> f64 {
    (value + 1.0) / 2.0
}
