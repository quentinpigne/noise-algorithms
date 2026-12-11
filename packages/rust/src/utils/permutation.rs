//! Seeded permutation table used to hash grid coordinates.
//!
//! Mirrors `_permutation.py` in the Python package and the `buildPermutation`
//! method of the TypeScript `PerlinNoise` base. The shuffle, its PRNG and its
//! integer-modulo index are part of the cross-language contract: the same seed
//! must yield the same table, and therefore the same field, in every package.
//! See the root `CLAUDE.md`.

use super::seeded_random::Xorshift32;

/// Number of distinct values in the table, one per grid cell along an axis.
/// Coordinates are folded onto it with `& 255`, so it must stay a power of two.
const SIZE: usize = 256;

/// A permutation table: the shuffled values `0..SIZE`, twice over.
pub(crate) type Permutation = [usize; SIZE * 2];

/// 2^63: from here on, every `f64` is an integer multiple of 2^11.
const TWO_POW_63: f64 = 9_223_372_036_854_775_808.0;

/// The lattice cell a floored coordinate falls in: `floor & 255`, as the
/// TypeScript and Python packages write it.
///
/// That expression means the same thing in both — the floor modulo 256, in
/// two's complement — but only because each language widens it its own way:
/// JavaScript's `&` wraps the operand modulo 2^32, and Python's integers are
/// unbounded. A plain `floor as i64` would not: Rust's float-to-int casts
/// *saturate*, so beyond 2^63 the cast pins to `i64::MAX` and `& 255` gives
/// 255 where the other packages give 0.
///
/// The cast is exact below 2^63, so it is used there. Above, every `f64` is a
/// multiple of 2^11 and therefore of 256, so the cell is 0. Infinities and NaN
/// land there too, as JavaScript's `ToInt32` sends them to 0.
pub(crate) fn lattice_cell(floor: f64) -> usize {
    if floor.abs() < TWO_POW_63 {
        (floor as i64 & 255) as usize
    } else {
        0
    }
}

/// Build a permutation table from `seed`.
///
/// The values `0..SIZE` are shuffled with a Fisher-Yates driven by
/// [`Xorshift32`], then the result is duplicated. The duplication is what lets
/// the octave engine index `table[h + offset]` with two values each up to
/// `SIZE - 1` without a bounds check: the sum never leaves the table.
pub(crate) fn build_permutation(seed: u32) -> Permutation {
    // The deck before shuffling: value i at index i.
    let mut array: [usize; SIZE] = core::array::from_fn(|i| i);
    let mut rng = Xorshift32::new(seed);

    // Fisher-Yates, walking down from the last index to 1. Rust ranges cannot
    // count down, hence the `.rev()`; the bound is inclusive because the
    // TypeScript loop runs while `i > 0`, so index 1 is still shuffled.
    for i in (1..=SIZE - 1).rev() {
        // The modulo is done in u32, as in the other packages, and only the
        // result is widened — `usize` is not 32 bits everywhere, and converting
        // first would truncate on a 16-bit target.
        let j = (rng.next_u32() % (i as u32 + 1)) as usize;
        array.swap(i, j);
    }

    core::array::from_fn(|i| array[i % SIZE])
}

#[cfg(test)]
mod tests {
    use super::*;

    // Reference tables read from a live TypeScript `PerlinNoise2D` instance
    // (packages/typescript/src/perlin-noise/perlin-noise.ts).

    #[test]
    fn matches_the_typescript_tables() {
        assert_eq!(
            &build_permutation(42)[..8],
            &[53, 37, 236, 207, 116, 34, 82, 127]
        );
        assert_eq!(
            &build_permutation(0)[..8],
            &[73, 3, 164, 38, 166, 23, 156, 148]
        );
        assert_eq!(
            &build_permutation(1)[..8],
            &[150, 158, 12, 60, 107, 149, 223, 53]
        );
        // The tail of the shuffled half: the first entries alone would not catch
        // a loop that stops one index short.
        assert_eq!(&build_permutation(42)[252..SIZE], &[54, 227, 148, 40]);
    }

    #[test]
    fn both_halves_are_identical() {
        let table = build_permutation(42);
        assert_eq!(&table[..SIZE], &table[SIZE..]);
    }

    #[test]
    fn the_shuffled_half_is_a_true_permutation() {
        // Every value in 0..SIZE exactly once. This is the property that catches
        // a mis-bounded shuffle — a swap index that can reach out of range, or a
        // loop that overwrites instead of exchanging.
        for seed in [0, 1, 42, u32::MAX] {
            let table = build_permutation(seed);
            let mut seen = [false; SIZE];

            for &value in &table[..SIZE] {
                assert!(!seen[value], "value {value} appears twice for seed {seed}");
                seen[value] = true;
            }

            assert!(
                seen.iter().all(|&s| s),
                "some value is missing for seed {seed}"
            );
        }
    }

    #[test]
    fn is_deterministic() {
        assert_eq!(build_permutation(42), build_permutation(42));
    }

    #[test]
    fn different_seeds_give_different_tables() {
        assert_ne!(build_permutation(1), build_permutation(2));
    }

    #[test]
    fn lattice_cell_folds_like_a_two_s_complement_mask() {
        assert_eq!(lattice_cell(0.0), 0);
        assert_eq!(lattice_cell(-0.0), 0);
        assert_eq!(lattice_cell(255.0), 255);
        assert_eq!(lattice_cell(256.0), 0);
        assert_eq!(lattice_cell(257.0), 1);
        // Negative floors wrap from the top, as `-1 & 255 == 255` everywhere.
        assert_eq!(lattice_cell(-1.0), 255);
        assert_eq!(lattice_cell(-256.0), 0);
        assert_eq!(lattice_cell(-257.0), 255);
    }

    #[test]
    fn lattice_cell_wraps_past_32_bits_like_the_other_packages() {
        // JavaScript wraps `&`'s operand modulo 2^32, Python does not wrap at
        // all; both agree on the low byte, and so must this.
        assert_eq!(lattice_cell(4_294_967_296.0 + 3.0), 3);
        assert_eq!(lattice_cell(-4_294_967_296.0 - 1.0), 255);
        assert_eq!(lattice_cell(9_007_199_254_740_991.0), 255); // 2^53 - 1
    }

    #[test]
    fn lattice_cell_does_not_saturate_past_63_bits() {
        // Where `as i64` would saturate to i64::MAX (low byte 255) or i64::MIN
        // (low byte 0), the true value is a multiple of 256.
        assert_eq!(lattice_cell(TWO_POW_63), 0);
        assert_eq!(lattice_cell(-TWO_POW_63), 0);
        assert_eq!(lattice_cell(1e300), 0);
        assert_eq!(lattice_cell(-1e300), 0);
        // Just below 2^63 the cast is exact, and the value a multiple of 1024.
        assert_eq!(lattice_cell(TWO_POW_63 - 1024.0), 0);
        // JavaScript's ToInt32 sends the non-finite values to 0.
        assert_eq!(lattice_cell(f64::INFINITY), 0);
        assert_eq!(lattice_cell(f64::NEG_INFINITY), 0);
        assert_eq!(lattice_cell(f64::NAN), 0);
    }

    #[test]
    fn the_zero_seed_is_shuffled() {
        // Zero is the library's default seed, and Xorshift32 remaps it rather
        // than stalling — so the table must not come back in its initial order.
        let table = build_permutation(0);
        let unshuffled: [usize; SIZE] = core::array::from_fn(|i| i);
        assert_ne!(&table[..SIZE], &unshuffled[..]);
    }
}
