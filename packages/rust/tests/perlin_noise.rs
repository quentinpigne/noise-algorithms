//! Perlin and fractal Perlin generators, through the public API.
//!
//! Holds the **cross-language conformance vectors**: the exact literals
//! asserted in `packages/typescript/tests/perlin-noise.spec.ts` and
//! `packages/python/tests/test_perlin.py`. The same seed must produce the same
//! field in every package — keep the three lists identical, and copy new
//! vectors from the other suites rather than regenerating them from this one.
//!
//! They are compared by their raw bits, never to a tolerance. The invariant
//! they guard is bit-for-bit identity, and a tolerance cannot express it: a
//! value may drift by thousands of ULPs and still pass, so the assertion would
//! agree while the field quietly differed. Comparing bits rather than with `==`
//! also tells `0.0` from `-0.0`, as TypeScript's `toBe` does. Each literal is
//! the shortest decimal that round-trips to its `f64`, which Rust parses to the
//! same bits as JavaScript and Python — its hex bits are in the comment beside
//! it, and asserted too.

use noise_algorithms::perlin_noise::{
    FractalPerlinNoise1D, FractalPerlinNoise2D, FractalPerlinNoise3D, FractalPerlinOptions,
    PerlinNoise1D, PerlinNoise2D, PerlinNoise3D, fractal_perlin_1d, fractal_perlin_2d,
    fractal_perlin_3d, perlin_1d, perlin_2d, perlin_3d,
};
use noise_algorithms::{
    FractalNoiseGenerator1D, FractalNoiseGenerator2D, FractalNoiseGenerator3D, FractalOptionsError,
    NoiseGenerator1D, NoiseGenerator2D, NoiseGenerator3D, Seed,
};

/// Assert `actual` is bit-for-bit the conformance vector `expected`, whose hex
/// bits the other suites document beside it.
#[track_caller]
fn assert_vector(actual: f64, expected: f64, expected_bits: u64) {
    // Guards the literal itself: a typo in a copied digit fails here, not
    // against the implementation.
    assert_eq!(
        expected.to_bits(),
        expected_bits,
        "the literal {expected:e} is mistyped"
    );
    assert_eq!(
        actual.to_bits(),
        expected_bits,
        "got {actual:e} ({:016x}), expected {expected:e} ({expected_bits:016x})",
        actual.to_bits()
    );
}

/// The options most tests need: a seed, everything else by default.
fn seeded(seed: impl Into<Seed>) -> FractalPerlinOptions {
    FractalPerlinOptions {
        seed: seed.into(),
        ..Default::default()
    }
}

mod single_octave {
    use super::*;

    #[test]
    fn is_deterministic_for_a_given_seed() {
        assert_eq!(
            PerlinNoise1D::new(42).noise(1.5).to_bits(),
            PerlinNoise1D::new(42).noise(1.5).to_bits()
        );
        assert_eq!(
            PerlinNoise2D::new(42).noise(1.5, 2.5).to_bits(),
            PerlinNoise2D::new(42).noise(1.5, 2.5).to_bits()
        );
        assert_eq!(
            PerlinNoise3D::new(42).noise(1.5, 2.5, 3.5).to_bits(),
            PerlinNoise3D::new(42).noise(1.5, 2.5, 3.5).to_bits()
        );
    }

    #[test]
    fn differs_between_seeds() {
        let a = PerlinNoise2D::new(1);
        let b = PerlinNoise2D::new(2);
        // A single octave can coincide at a symmetric point (e.g. cell
        // centres), so compare across several off-lattice points.
        let points = [(0.3, 0.7), (1.3, 2.7), (4.2, 1.8)];
        assert!(points.iter().any(|&(x, y)| a.noise(x, y) != b.noise(x, y)));
    }

    #[test]
    fn treats_seed_zero_as_a_valid_deterministic_seed() {
        assert_eq!(
            PerlinNoise2D::new(0).noise(1.5, 2.5).to_bits(),
            PerlinNoise2D::default().noise(1.5, 2.5).to_bits()
        );
    }

    #[test]
    fn keeps_output_within_bounds_across_many_samples() {
        let perlin = PerlinNoise3D::new(42);
        for i in 0..1000 {
            let i = f64::from(i);
            let value = perlin.noise(i * 0.37, i * 1.13, i * 2.71);
            assert!((-1.0..=1.0).contains(&value), "{value} out of [-1, 1]");
        }
    }

    #[test]
    fn exercises_the_3d_gradient_set_across_a_wide_sweep() {
        // The `h & 15` selection reaches every gradient; a wide sweep should
        // stay bounded and produce many distinct values.
        let perlin = PerlinNoise3D::new(7);
        let mut values: Vec<u64> = (0..200)
            .map(|i| {
                let i = f64::from(i);
                perlin.noise(i * 0.5, i * 0.25, i * 0.75).to_bits()
            })
            .collect();
        values.sort_unstable();
        values.dedup();
        assert!(values.len() > 100);
    }

    #[test]
    fn exposes_one_shot_functions_matching_the_generators() {
        assert_eq!(
            perlin_1d(0.5, 42).to_bits(),
            PerlinNoise1D::new(42).noise(0.5).to_bits()
        );
        assert_eq!(
            perlin_2d(1.5, 2.5, 42).to_bits(),
            PerlinNoise2D::new(42).noise(1.5, 2.5).to_bits()
        );
        assert_eq!(
            perlin_3d(1.5, 2.5, 3.5, 42).to_bits(),
            PerlinNoise3D::new(42).noise(1.5, 2.5, 3.5).to_bits()
        );
    }
}

mod fractal {
    use super::*;

    #[test]
    fn generates_fractal_1d_perlin_noise() {
        let value = fractal_perlin_1d(0.5, &seeded(42)).unwrap();
        assert_vector(value, -0.02143353418166667, 0xbf95f2ac21644eb3);
    }

    #[test]
    fn generates_fractal_2d_perlin_noise() {
        let value = fractal_perlin_2d(0.5, 0.5, &seeded(42)).unwrap();
        assert_vector(value, 2.338095654778e-5, 0x3ef88447197c25d4);
    }

    #[test]
    fn generates_fractal_3d_perlin_noise() {
        let value = fractal_perlin_3d(0.5, 0.5, 0.5, &seeded(42)).unwrap();
        assert_vector(value, 0.021326036454289054, 0x3f95d67e147f7673);
    }

    #[test]
    fn defaults_to_the_documented_parameters() {
        // Four octaves, lacunarity 2, persistence 0.5, frequency 0.01.
        let explicit = FractalPerlinNoise2D::new(&FractalPerlinOptions {
            octaves: Some(4),
            lacunarity: 2.0,
            persistence: 0.5,
            frequency: 0.01,
            ..Default::default()
        })
        .unwrap();
        let default = FractalPerlinNoise2D::default();
        for (x, y) in [(1.5, 2.5), (-70.25, 31.125), (1234.5, -987.75)] {
            assert_eq!(
                default.noise(x, y).to_bits(),
                explicit.noise(x, y).to_bits()
            );
        }
    }

    #[test]
    fn changes_output_with_the_number_of_octaves() {
        let octaves = |count| {
            FractalPerlinNoise2D::new(&FractalPerlinOptions {
                seed: 42.into(),
                octaves: Some(count),
                ..Default::default()
            })
            .unwrap()
            .noise(1.5, 2.5)
        };
        assert_ne!(octaves(1), octaves(6));
    }

    #[test]
    fn exposes_one_shot_functions_matching_the_generators() {
        let options = FractalPerlinOptions {
            seed: 42.into(),
            octaves: Some(3),
            ..Default::default()
        };
        assert_eq!(
            fractal_perlin_1d(1.5, &options).unwrap().to_bits(),
            FractalPerlinNoise1D::new(&options)
                .unwrap()
                .noise(1.5)
                .to_bits()
        );
        assert_eq!(
            fractal_perlin_2d(1.5, 2.5, &options).unwrap().to_bits(),
            FractalPerlinNoise2D::new(&options)
                .unwrap()
                .noise(1.5, 2.5)
                .to_bits()
        );
        assert_eq!(
            fractal_perlin_3d(1.5, 2.5, 3.5, &options)
                .unwrap()
                .to_bits(),
            FractalPerlinNoise3D::new(&options)
                .unwrap()
                .noise(1.5, 2.5, 3.5)
                .to_bits()
        );
    }

    #[test]
    fn generators_fulfil_their_traits() {
        // Checked by the compiler: each call only builds if the bound holds.
        fn single_1d(_: &impl NoiseGenerator1D) {}
        fn single_2d(_: &impl NoiseGenerator2D) {}
        fn single_3d(_: &impl NoiseGenerator3D) {}
        fn fractal_1d(_: &impl FractalNoiseGenerator1D) {}
        fn fractal_2d(_: &impl FractalNoiseGenerator2D) {}
        fn fractal_3d(_: &impl FractalNoiseGenerator3D) {}

        single_1d(&PerlinNoise1D::default());
        single_2d(&PerlinNoise2D::default());
        single_3d(&PerlinNoise3D::default());
        fractal_1d(&FractalPerlinNoise1D::default());
        fractal_2d(&FractalPerlinNoise2D::default());
        fractal_3d(&FractalPerlinNoise3D::default());
        // A fractal generator is still a noise generator.
        single_2d(&FractalPerlinNoise2D::default());
    }

    #[test]
    fn generators_can_be_used_as_trait_objects() {
        let generators: [Box<dyn NoiseGenerator2D>; 2] = [
            Box::new(PerlinNoise2D::new(42)),
            Box::new(FractalPerlinNoise2D::new(&seeded(42)).unwrap()),
        ];
        for generator in &generators {
            assert!((-1.0..=1.0).contains(&generator.noise(1.5, 2.5)));
        }
    }

    #[test]
    fn generators_can_be_shared_across_threads() {
        fn shareable<T: Send + Sync>() {}
        shareable::<PerlinNoise3D>();
        shareable::<FractalPerlinNoise3D>();
    }
}

mod weighted_and_independent_octaves {
    use super::*;

    fn independent() -> FractalPerlinOptions {
        FractalPerlinOptions {
            seed: 42.into(),
            amplitudes: Some(vec![1.0, 2.0, 0.0, 1.0]),
            independent_octaves: true,
            frequency: 0.25,
            ..Default::default()
        }
    }

    // Cross-language conformance vectors: the octave sources are drawn from
    // the seed in a fixed order, and every package must draw the same ones.
    #[test]
    fn generates_independent_1d_octaves() {
        let value = fractal_perlin_1d(0.5, &independent()).unwrap();
        assert_vector(value, 0.060837062084114574, 0x3faf260910126dc4);
    }

    #[test]
    fn generates_independent_2d_octaves() {
        let value = fractal_perlin_2d(0.5, 0.5, &independent()).unwrap();
        assert_vector(value, 0.33682886946882246, 0x3fd58e9aacade759);
    }

    #[test]
    fn generates_independent_3d_octaves() {
        let value = fractal_perlin_3d(0.5, 0.5, 0.5, &independent()).unwrap();
        assert_vector(value, -0.01860693052720046, 0xbf930db1f85f822d);
    }

    #[test]
    fn weights_shared_octaves() {
        let options = FractalPerlinOptions {
            seed: 42.into(),
            amplitudes: Some(vec![1.0, 2.0, 0.0, 1.0]),
            frequency: 0.25,
            ..Default::default()
        };
        let value = fractal_perlin_2d(0.5, 0.5, &options).unwrap();
        assert_vector(value, 0.033605902542557374, 0x3fa134caf8bee5d3);
    }

    #[test]
    fn does_not_cross_zero_at_the_origin_with_independent_octaves() {
        // A shared source is zero on its lattice, the origin first; offset
        // octaves are not.
        let shared = fractal_perlin_3d(0.0, 0.0, 0.0, &seeded("monde")).unwrap();
        assert_vector(shared, 0.0, 0x0000000000000000);

        let options = FractalPerlinOptions {
            independent_octaves: true,
            ..seeded("monde")
        };
        let independent = fractal_perlin_3d(0.0, 0.0, 0.0, &options).unwrap();
        assert_vector(independent, -0.15382253414265762, 0xbfc3b074f0c3e952);
    }

    #[test]
    fn keeps_plain_fbm_when_every_weight_is_one() {
        let weighted = FractalPerlinNoise2D::new(&FractalPerlinOptions {
            amplitudes: Some(vec![1.0, 1.0, 1.0]),
            ..seeded(9)
        })
        .unwrap();
        let counted = FractalPerlinNoise2D::new(&FractalPerlinOptions {
            octaves: Some(3),
            ..seeded(9)
        })
        .unwrap();
        for (x, y) in [(1.5, 2.5), (-7.25, 3.125)] {
            assert_eq!(
                weighted.noise(x, y).to_bits(),
                counted.noise(x, y).to_bits()
            );
        }
    }

    #[test]
    fn skips_an_octave_weighted_zero() {
        // A zero drops the octave from the sum and from the normalisation
        // alike.
        let weighted = FractalPerlinNoise2D::new(&FractalPerlinOptions {
            amplitudes: Some(vec![1.0, 0.0]),
            ..seeded(9)
        })
        .unwrap();
        let single = FractalPerlinNoise2D::new(&FractalPerlinOptions {
            octaves: Some(1),
            ..seeded(9)
        })
        .unwrap();
        assert_eq!(
            weighted.noise(1.5, 2.5).to_bits(),
            single.noise(1.5, 2.5).to_bits()
        );
    }

    #[test]
    fn stays_within_bounds() {
        let noise = FractalPerlinNoise3D::new(&FractalPerlinOptions {
            amplitudes: Some(vec![1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0]),
            independent_octaves: true,
            frequency: 0.01,
            ..seeded(3)
        })
        .unwrap();
        for i in 0..1000 {
            let i = f64::from(i);
            let value = noise.noise(i * 3.7, i * 1.3, i * 2.9);
            assert!((-1.0..=1.0).contains(&value), "{value} out of [-1, 1]");
        }
    }

    #[test]
    fn is_deterministic_and_differs_from_the_shared_field() {
        let options = FractalPerlinOptions {
            independent_octaves: true,
            octaves: Some(5),
            ..seeded("det")
        };
        let a = FractalPerlinNoise2D::new(&options)
            .unwrap()
            .noise(12.3, 45.6);
        let b = FractalPerlinNoise2D::new(&options)
            .unwrap()
            .noise(12.3, 45.6);
        assert_eq!(a.to_bits(), b.to_bits());

        let shared = FractalPerlinOptions {
            independent_octaves: false,
            ..options
        };
        assert_ne!(
            a,
            FractalPerlinNoise2D::new(&shared)
                .unwrap()
                .noise(12.3, 45.6)
        );
    }

    #[test]
    fn refuses_amplitudes_it_cannot_honour() {
        let refused = |amplitudes: &[f64]| {
            FractalPerlinNoise2D::new(&FractalPerlinOptions {
                amplitudes: Some(amplitudes.to_vec()),
                ..Default::default()
            })
            .unwrap_err()
        };
        assert_eq!(refused(&[]), FractalOptionsError::EmptyAmplitudes);
        assert_eq!(refused(&[0.0, 0.0]), FractalOptionsError::ZeroAmplitudes);
        assert_eq!(
            refused(&[1.0, f64::NAN]),
            FractalOptionsError::NonFiniteAmplitude
        );
        assert_eq!(
            refused(&[1.0, f64::INFINITY]),
            FractalOptionsError::NonFiniteAmplitude
        );
    }

    #[test]
    fn refuses_octaves_and_amplitudes_together() {
        // `amplitudes` sets the number of octaves: a second count would
        // conflict.
        let options = FractalPerlinOptions {
            amplitudes: Some(vec![1.0, 1.0]),
            octaves: Some(2),
            ..Default::default()
        };
        assert_eq!(
            FractalPerlinNoise2D::new(&options).unwrap_err(),
            FractalOptionsError::OctavesAndAmplitudes
        );
        // The one-shots refuse them alike.
        assert!(fractal_perlin_2d(0.5, 0.5, &options).is_err());
    }

    #[test]
    fn refuses_zero_octaves() {
        // Rust-specific: the other packages divide by zero instead.
        let options = FractalPerlinOptions {
            octaves: Some(0),
            ..Default::default()
        };
        assert_eq!(
            FractalPerlinNoise1D::new(&options).unwrap_err(),
            FractalOptionsError::ZeroOctaves
        );
    }
}

mod string_seeds {
    use super::*;

    // Cross-language conformance vector: a string seed is hashed (FNV-1a) to
    // an integer, identically in every package.
    #[test]
    fn hashes_a_string_seed_to_a_deterministic_field() {
        let value = fractal_perlin_2d(0.5, 0.5, &seeded("hello")).unwrap();
        assert_vector(value, -0.01500367218449442, 0xbf8eba3ecad18713);
    }

    #[test]
    fn gives_different_fields_for_different_string_seeds() {
        let a = fractal_perlin_2d(1.5, 2.5, &seeded("alpha")).unwrap();
        let b = fractal_perlin_2d(1.5, 2.5, &seeded("beta")).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn accepts_owned_strings_and_their_hash_alike() {
        let borrowed = fractal_perlin_2d(0.5, 0.5, &seeded("hello")).unwrap();
        let owned = fractal_perlin_2d(0.5, 0.5, &seeded(String::from("hello"))).unwrap();
        let hashed = fractal_perlin_2d(0.5, 0.5, &seeded(1_335_831_723_u32)).unwrap();
        assert_eq!(borrowed.to_bits(), owned.to_bits());
        assert_eq!(borrowed.to_bits(), hashed.to_bits());
    }
}
