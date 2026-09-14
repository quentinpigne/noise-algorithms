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

/// Build a permutation table from `seed`.
///
/// The values `0..SIZE` are shuffled with a Fisher-Yates driven by
/// [`Xorshift32`], then the result is duplicated. The duplication is what lets
/// the octave engine index `table[h + offset]` with two values each up to
/// `SIZE - 1` without a bounds check: the sum never leaves the table.
pub(crate) fn build_permutation(seed: u32) -> [usize; SIZE * 2] {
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
    fn the_zero_seed_is_shuffled() {
        // Zero is the library's default seed, and Xorshift32 remaps it rather
        // than stalling — so the table must not come back in its initial order.
        let table = build_permutation(0);
        let unshuffled: [usize; SIZE] = core::array::from_fn(|i| i);
        assert_ne!(&table[..SIZE], &unshuffled[..]);
    }
}
