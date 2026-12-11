//! Deterministic pseudo-random helpers shared by every noise algorithm.
//!
//! Both mirror `packages/typescript/src/utils/seeded-random.ts` and the Python
//! equivalents operation for operation — the same seed must yield the same
//! stream in every package. See the root `CLAUDE.md`.

/// Replacement for a zero seed: 2^32 / φ, the usual "nothing up my sleeve"
/// constant. Its only requirement is being non-zero — the value itself is
/// arbitrary, but it is part of the cross-language contract, so it must stay
/// identical in the TypeScript and Python packages.
const ZERO_SEED_FALLBACK: u32 = 0x9e37_79b9;

/// Deterministic xorshift32 PRNG yielding `u32` values.
///
/// Portable bit-for-bit: it uses only 32-bit integer operations, which is what
/// lets the same seed produce the same noise field in every language. Don't
/// change it without updating the TypeScript and Python ports and the
/// conformance vectors in all three test suites.
#[derive(Debug)]
pub(crate) struct Xorshift32 {
    x: u32,
}

impl Xorshift32 {
    /// Seed the generator.
    ///
    /// A zero seed is remapped, because xorshift cannot start from the zero
    /// state — it would stay there forever. Seed `0` is the library's default,
    /// so this branch is the common path, not an edge case.
    ///
    /// A consequence worth knowing: seed `0` and seed
    /// `ZERO_SEED_FALLBACK` are aliases, and produce the same field. Every
    /// package behaves this way, so it is conformant rather than a defect.
    pub(crate) fn new(seed: u32) -> Self {
        let x = if seed == 0 { ZERO_SEED_FALLBACK } else { seed };
        Self { x }
    }

    /// Advance the state and return the next value.
    ///
    /// The three shift-xor steps are the algorithm itself; their widths (13, 17,
    /// 5) and their order are what define the stream. In TypeScript each step
    /// ends in `>>> 0` to force the result back into a uint32 — here the `u32`
    /// type already guarantees it, so those masks simply disappear.
    pub(crate) fn next_u32(&mut self) -> u32 {
        self.x ^= self.x << 13;
        self.x ^= self.x >> 17;
        self.x ^= self.x << 5;
        self.x
    }
}

/// FNV-1a hash of a string's UTF-8 bytes, used to turn a string seed into an
/// integer one — so named seeds like `"my-world"` work anywhere a number does.
///
/// Rust's `str` is UTF-8 by construction, so `as_bytes` replaces the hand-rolled
/// `utf8Bytes` the TypeScript package needs to stay free of `TextEncoder`; both
/// yield the same bytes, multi-byte code points included.
///
/// `wrapping_mul` is the counterpart of TypeScript's `Math.imul(..) >>> 0`: the
/// overflow is the algorithm, not a bug, and Rust would otherwise panic on it in
/// debug builds.
pub(crate) fn fnv1a32(text: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;

    for &byte in text.as_bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }

    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    // Reference values produced by the TypeScript implementation
    // (packages/typescript/src/utils/seeded-random.ts).

    fn take(generator: &mut Xorshift32, count: usize) -> Vec<u32> {
        (0..count).map(|_| generator.next_u32()).collect()
    }

    #[test]
    fn xorshift32_matches_the_typescript_stream() {
        assert_eq!(
            take(&mut Xorshift32::new(42), 5),
            vec![11355432, 2836018348, 476557059, 3648046016, 3759983556]
        );
        assert_eq!(
            take(&mut Xorshift32::new(1), 3),
            vec![270369, 67634689, 2647435461]
        );
    }

    #[test]
    fn xorshift32_is_deterministic() {
        assert_eq!(
            take(&mut Xorshift32::new(42), 8),
            take(&mut Xorshift32::new(42), 8)
        );
    }

    #[test]
    fn xorshift32_remaps_the_zero_seed() {
        // Zero is the library's default seed, and a xorshift starting from the
        // zero state stays there forever, so it is remapped to the golden-ratio
        // constant. These are the values TypeScript produces for seed 0.
        assert_eq!(
            take(&mut Xorshift32::new(0), 3),
            vec![1359758873, 3761132862, 2075758394]
        );
        assert_eq!(
            take(&mut Xorshift32::new(0), 5),
            take(&mut Xorshift32::new(ZERO_SEED_FALLBACK), 5)
        );
    }

    #[test]
    fn xorshift32_separates_neighbouring_seeds() {
        assert_ne!(
            take(&mut Xorshift32::new(1), 4),
            take(&mut Xorshift32::new(2), 4)
        );
    }

    #[test]
    fn fnv1a32_matches_the_typescript_hashes() {
        assert_eq!(fnv1a32("hello"), 1335831723);
        assert_eq!(fnv1a32("a"), 3826002220);
        assert_eq!(fnv1a32("my-world"), 1212557670);
    }

    #[test]
    fn fnv1a32_of_the_empty_string_is_the_offset_basis() {
        // No byte is consumed, so the basis must come back untouched — this
        // catches an initialisation that mixes something in too early.
        assert_eq!(fnv1a32(""), 2166136261);
    }

    #[test]
    fn fnv1a32_hashes_multibyte_utf8() {
        // 2-byte (é), 3-byte (→) and 4-byte (𝄞, a surrogate pair in JS) code
        // points at once: proves as_bytes() agrees with the hand-rolled
        // utf8Bytes on the TypeScript side.
        assert_eq!(fnv1a32("héllo→𝄞"), 275340895);
    }

    #[test]
    fn fnv1a32_separates_similar_strings() {
        assert_ne!(fnv1a32("alpha"), fnv1a32("beta"));
        assert_ne!(fnv1a32("hello"), fnv1a32("hellp"));
    }
}
