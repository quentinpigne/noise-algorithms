# Changelog

All notable changes to the `noise-algorithms` Rust crate are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - Unreleased

### Added

- Perlin noise in 1D, 2D and 3D, bit-for-bit identical to the TypeScript and
  Python packages (same conformance vectors, same image snapshots), in the
  `perlin_noise` module:
  - single-octave generators `PerlinNoise{1,2,3}D` and one-shot functions
    `perlin_{1,2,3}d`;
  - fractal (fBm) generators `FractalPerlinNoise{1,2,3}D` and one-shot functions
    `fractal_perlin_{1,2,3}d`, configured by `FractalPerlinOptions` (`octaves`,
    `lacunarity`, `persistence`, `frequency`), with weighted octaves
    (`amplitudes`) and independent octaves (`independent_octaves`). The options
    are set with chained `with_*` methods
    (`FractalPerlinOptions::default().with_seed(42).with_octaves(6)`); the
    struct is `#[non_exhaustive]`, so a new option can come in a minor release;
  - region one-shots `perlin_line` / `perlin_grid` / `perlin_volume` and their
    `fractal_perlin_…` counterparts.
- `Seed`: any integer (taken modulo 2³²) or string (hashed with FNV-1a) selects
  the field.
- The `FractalNoiseGenerator{1,2,3}D` traits, and `FractalOptionsError` for the
  fractal options that cannot be honoured — including zero octaves, which the
  other packages do not reject.
- Region sampling for any generator: `sample_line` / `sample_grid` /
  `sample_volume` over a `LineRegion` / `GridRegion` / `VolumeRegion`.
- `to_unit_range`, remapping `[-1, 1]` to `[0, 1]`.
- An image-rendering example (`cargo run --example generate_images`).

- Initial Cargo crate scaffolding for the pure-Rust port of the library: package
  metadata for crates.io, an `src/` layout and the `NoiseGenerator{1,2,3}D` traits
  describing the generator contract (mirroring the TypeScript interfaces and the
  Python protocols).
- CI integration (`cargo fmt --check`, `cargo clippy`, `cargo test`,
  `cargo build`), a snapshot job that verifies packaging with
  `cargo publish --dry-run`, and a release job publishing to crates.io on
  `rust-v*` tags via OIDC trusted publishing.
