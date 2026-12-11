# Changelog

All notable changes to the `noise-algorithms` Rust crate are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - Unreleased

First public release. The same seed produces the same field, bit for bit, as
the TypeScript and Python packages at 1.1.0, and the output spans the full
`[-1, 1]` range.

### Added

- Perlin noise in 1D/2D/3D, single-octave and fractal (fBm), each as a reusable
  generator and a one-shot function, in the `perlin_noise` module:
  - single octave — `PerlinNoise{1,2,3}D` / `perlin_{1,2,3}d`
  - fractal — `FractalPerlinNoise{1,2,3}D` / `fractal_perlin_{1,2,3}d`
- `FractalPerlinOptions`, with the options and defaults of the other packages:
  `octaves`, `lacunarity`, `persistence`, `frequency`, weighted octaves
  (`amplitudes`) and independent octaves (`independent_octaves`). They are set
  with chained `with_*` methods
  (`FractalPerlinOptions::default().with_seed(42).with_octaves(6)`); the struct
  is `#[non_exhaustive]`, so a new option can come in a minor release.
- `FractalOptionsError`, returned by the fractal constructors and one-shots for
  the options they cannot honour — including zero octaves, which the other
  packages do not reject.
- The per-dimension traits `NoiseGenerator{1,2,3}D` and
  `FractalNoiseGenerator{1,2,3}D`, for generic code and trait objects. Every
  generator also has `noise` as an inherent method, so calling it needs no
  import.
- Region sampling — `sample_line` / `sample_grid` / `sample_volume` over any
  generator and a `LineRegion` / `GridRegion` / `VolumeRegion`, plus
  per-algorithm one-shots (`perlin_grid`, `fractal_perlin_grid`, …).
- `to_unit_range` helper to remap output from `[-1, 1]` to `[0, 1]`.
- `Seed`: any integer (taken modulo 2³²) or string (hashed with FNV-1a, so named
  seeds like `"my-world"` work).
- Pure Rust with no runtime dependencies and no `unsafe` (`png` is a
  dev-dependency, used only by the image tests and the `generate_images`
  example). Requires Rust 1.85 or newer (edition 2024).
