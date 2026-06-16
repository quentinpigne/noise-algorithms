# CLAUDE.md — Rust package

`noise-algorithms` — pure Rust crate (no runtime deps), `#![forbid(unsafe_code)]`,
edition 2024, MSRV 1.85 (enforced by a pinned CI job, not just declared),
published to crates.io. Read the root `CLAUDE.md` first for the cross-language
invariant and architecture.

**Status:** scaffold. The CI/release wiring and the `NoiseGenerator{1,2,3}D`
traits exist; the Perlin generators, the fractal engine, sampling and
`to_unit_range` are not written yet.

## Commands (run from `packages/rust`)

```sh
cargo test                          # unit + doc tests
cargo fmt                           # format; fmt --check in CI
cargo clippy --all-targets          # lint; CI adds -D warnings
cargo build --release               # build
cargo publish --dry-run             # what the snapshot job verifies
```

## Layout

- `src/lib.rs` — crate root: module wiring and the public re-exports.
- `src/noise_generator.rs` — the `NoiseGenerator{1,2,3}D` traits (one octave).

Planned, to mirror the TypeScript and Python packages:
`fractal_noise_generator.rs` (the `FractalNoiseGenerator{1,2,3}D` traits + the
dimension-agnostic fBm engine), `perlin_noise/` (abstract octave engine +
`PerlinNoise{1,2,3}D` / `FractalPerlinNoise{1,2,3}D` and their one-shot fns),
`sampling.rs`, `output_range.rs` (`to_unit_range`), and a private `utils`
(`xorshift32`, `fnv1a32`, `fade`, `lerp`).

## Conventions & gotchas

- **Naming:** homogeneous with the other packages, only the casing changes —
  types stay `PerlinNoise2D`, free functions become `perlin_2d` (snake_case, as
  in Python).
- **Options:** the TS options object / Python keyword-only arguments become an
  options struct built with `..Default::default()`. Keep the same field names
  and the same defaults (`seed = 0`, `octaves = 4`, `lacunarity = 2`,
  `persistence = 0.5`, `frequency = 0.01`).
- **Seed** is `number | string` elsewhere; in Rust that means an `enum` or an
  `Into<Seed>` bound accepting both an integer and a `&str` (hashed with FNV-1a
  over UTF-8 bytes).
- **f64 determinism** — the invariant that must not break:
  - `UNIT` must be **computed** as `1.0 / 2f64.sqrt()`, never
    `std::f64::consts::FRAC_1_SQRT_2` (they can differ by an ULP).
  - No FMA fusion, and keep the **order of operations** identical to the TS and
    Python sources — reassociating a sum changes the last bits.
  - 32-bit PRNG state: use `u32` with wrapping arithmetic (`wrapping_mul`,
    `wrapping_add`) to match the masked JS/Python integer ops.
- **Conformance:** the golden vectors are the exact same numeric literals as
  `packages/typescript/tests/perlin-noise.spec.ts` and
  `packages/python/tests/test_perlin.py`. Copy them verbatim; do not regenerate
  them from the Rust implementation.
- `cargo publish` runs from CI on `rust-v*` tags; the version comes from the tag
  via `cargo set-version` and is **not** committed. Don't bump `Cargo.toml`
  by hand for a release.
