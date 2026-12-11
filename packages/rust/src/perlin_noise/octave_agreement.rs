//! The unrolled octave must equal the generic engine, bit for bit.
//!
//! The bundled dimensions unroll their octave and their fractal loop for
//! speed, and the generic engines they no longer run stay as the executable
//! specification.
//!
//! Two implementations of the same maths is exactly the kind of drift the
//! cross-language invariant cannot survive, so it is pinned here: the fast path
//! must equal the generic one **bit for bit**, not merely to a tolerance. A
//! rounding difference is a field difference, and a field difference is a
//! different world from the same seed.
//!
//! Mirrors `octave-agreement.spec.ts` and `test_octave_agreement.py`. It lives
//! inside the crate, not in `tests/`, because the generic engines are
//! crate-private.

use super::{
    FractalPerlinNoise1D, FractalPerlinNoise2D, FractalPerlinNoise3D, FractalPerlinOptions,
    PerlinNoise, PerlinNoise1D, PerlinNoise2D, PerlinNoise3D,
};
use crate::Seed;
use crate::fractal_noise_generator::FractalNoiseGenerator;

/// Assert two values share their raw bits: two values that print alike, or
/// compare equal like `0.0` and `-0.0`, can still differ.
#[track_caller]
fn assert_same_bits(unrolled: f64, generic: f64) {
    assert_eq!(
        unrolled.to_bits(),
        generic.to_bits(),
        "unrolled {unrolled:e} != generic {generic:e}"
    );
}

fn seeds() -> [Seed; 5] {
    [
        0.into(),
        1.into(),
        42.into(),
        "agreement".into(),
        "ünïcødé".into(),
    ]
}

/// Fractional steps, both signs, and the cell borders the fade turns over.
fn coordinates() -> Vec<f64> {
    let walked = (0..61).map(|i| f64::from(i - 30) * 0.37);
    walked
        .chain([0.0, -0.0, 1.0, -1.0, 255.0, 256.0, -256.0, 0.5, -0.5, 1e6])
        .collect()
}

#[test]
fn matches_in_1d_and_2d() {
    let coordinates = coordinates();
    for seed in seeds() {
        let one = PerlinNoise1D::new(seed);
        let two = PerlinNoise2D::new(seed);

        for &x in &coordinates {
            assert_same_bits(one.noise(x), one.octave(&[x]));
            for &y in &coordinates[..12] {
                assert_same_bits(two.noise(x, y), two.octave(&[x, y]));
            }
        }
    }
}

#[test]
fn matches_in_3d() {
    let coordinates = coordinates();
    for seed in seeds() {
        let three = PerlinNoise3D::new(seed);

        for &x in &coordinates {
            for &y in &coordinates[..8] {
                for &z in &coordinates[..5] {
                    assert_same_bits(three.noise(x, y, z), three.octave(&[x, y, z]));
                }
            }
        }
    }
}

/// Run every dimension's unrolled loop against the generic engine.
fn assert_fractals_agree(options: &FractalPerlinOptions) {
    let one = FractalPerlinNoise1D::new(options).unwrap();
    let two = FractalPerlinNoise2D::new(options).unwrap();
    let three = FractalPerlinNoise3D::new(options).unwrap();

    for &x in &coordinates()[..20] {
        assert_same_bits(one.noise(x), one.fractal(&[x]));
        assert_same_bits(two.noise(x, x * 0.3), two.fractal(&[x, x * 0.3]));
        assert_same_bits(
            three.noise(x, x * 0.3, x * 0.7),
            three.fractal(&[x, x * 0.3, x * 0.7]),
        );
    }
}

// Every dimension unrolls its own stacking loop, so every dimension is pinned.
#[test]
fn matches_for_stacked_octaves_whatever_the_fractal_settings() {
    // Odd counts and non-default lacunarity: the loop must accumulate in the
    // same order, not just reach the same total.
    for octaves in [1, 2, 3, 7] {
        for lacunarity in [2.0, 1.87] {
            assert_fractals_agree(
                &FractalPerlinOptions::default()
                    .with_seed("agreement")
                    .with_octaves(octaves)
                    .with_lacunarity(lacunarity)
                    .with_persistence(0.43)
                    .with_frequency(0.017),
            );
        }
    }
}

// Weighted and independent octaves take their own loop: pin it too.
#[test]
fn matches_for_weighted_and_independent_octaves() {
    for independent_octaves in [false, true] {
        for amplitudes in [
            vec![1.0],
            vec![1.0, 0.0, 2.0, 0.5],
            vec![0.0, 1.0, 1.0, 2.0, 2.0, 1.0],
        ] {
            assert_fractals_agree(
                &FractalPerlinOptions::default()
                    .with_seed("agreement")
                    .with_amplitudes(amplitudes)
                    .with_independent_octaves(independent_octaves)
                    .with_lacunarity(2.0)
                    .with_persistence(0.5)
                    .with_frequency(0.013),
            );
        }
    }
}
