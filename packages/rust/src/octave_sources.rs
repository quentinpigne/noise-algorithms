//! The sources of a fractal generator's octaves: one shared, or one each.
//!
//! Mirrors `octave-sources.ts` in the TypeScript package and
//! `_octave_sources.py` in the Python one, draw for draw: the order below is
//! part of the cross-language invariant. Algorithm-agnostic, so it sits next to
//! the fractal engine rather than with Perlin.

use crate::Seed;
use crate::utils::Xorshift32;

/// A coordinate offset spans one period of the permutation lattice.
const OFFSET_RANGE: f64 = 256.0;

/// `2^32`: turns a `u32` draw into `[0, 1)`, exactly.
const UINT32_RANGE: f64 = 4_294_967_296.0;

/// Offsets drawn per octave, whatever the dimension: x, y, then z.
pub(crate) const OFFSET_AXES: usize = 3;

/// The source each octave samples, and where it samples it from.
#[derive(Clone, Debug)]
pub(crate) enum OctaveSources<T> {
    /// Plain fBm: every octave samples the one source built from the seed, at
    /// no offset.
    Shared(T),
    /// One source and one offset per octave, zero-weighted octaves included.
    Independent(Vec<OctaveSource<T>>),
}

/// An independent octave's own source, and the offset added to its
/// coordinates.
#[derive(Clone, Debug)]
pub(crate) struct OctaveSource<T> {
    pub(crate) source: T,
    /// x, y and z, whatever the dimension: a 1D or 2D generator ignores the
    /// trailing ones.
    pub(crate) offset: [f64; OFFSET_AXES],
}

impl<T> OctaveSources<T> {
    /// Build the sources of `count` octaves, `make` turning a seed into one.
    ///
    /// Independent, the seed drives an xorshift32 stream: for each octave in
    /// turn, one draw seeds its source, then three draws give its x, y and z
    /// offsets in `[0, 256)`. Three offsets are drawn in every dimension, so a
    /// 2D generator reads the same stream as a 3D one and simply leaves z
    /// unused.
    pub(crate) fn new(
        seed: Seed,
        count: usize,
        independent: bool,
        make: impl Fn(u32) -> T,
    ) -> Self {
        if !independent {
            return Self::Shared(make(seed.value()));
        }

        let mut random = Xorshift32::new(seed.value());
        let mut octaves = Vec::with_capacity(count);
        for _ in 0..count {
            // One statement per draw: the order — source, x, y, z — is the
            // invariant, so it is spelled out rather than left to an iterator.
            let source = make(random.next_u32());
            let x = offset(random.next_u32());
            let y = offset(random.next_u32());
            let z = offset(random.next_u32());
            octaves.push(OctaveSource {
                source,
                offset: [x, y, z],
            });
        }
        Self::Independent(octaves)
    }
}

/// Turn a `u32` draw into an offset in `[0, 256)`: `draw / 2^32 × 256`, in that
/// order. The conversion to `f64` is exact.
fn offset(draw: u32) -> f64 {
    f64::from(draw) / UINT32_RANGE * OFFSET_RANGE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shared_source_is_built_once_from_the_seed() {
        let OctaveSources::Shared(seed) = OctaveSources::new(Seed::from(42), 4, false, |s| s)
        else {
            panic!("expected a shared source");
        };
        assert_eq!(seed, 42);
    }

    #[test]
    fn independent_sources_draw_source_then_x_y_z_per_octave() {
        let OctaveSources::Independent(octaves) =
            OctaveSources::new(Seed::from(42), 2, true, |s| s)
        else {
            panic!("expected independent sources");
        };
        // The xorshift32 stream for seed 42, as asserted in `seeded_random`.
        let stream = [
            11_355_432_u32,
            2_836_018_348,
            476_557_059,
            3_648_046_016,
            3_759_983_556,
        ];
        assert_eq!(octaves.len(), 2);
        assert_eq!(octaves[0].source, stream[0]);
        assert_eq!(
            octaves[0].offset,
            [offset(stream[1]), offset(stream[2]), offset(stream[3])]
        );
        assert_eq!(octaves[1].source, stream[4]);
    }

    #[test]
    fn offsets_span_one_lattice_period() {
        assert_eq!(offset(0), 0.0);
        assert_eq!(offset(1 << 31), 128.0);
        assert!(offset(u32::MAX) < 256.0);
    }
}
