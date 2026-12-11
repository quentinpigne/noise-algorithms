# CLAUDE.md — Rust package

`noise-algorithms` — pure Rust crate (no runtime deps), `#![forbid(unsafe_code)]`,
edition 2024, MSRV 1.85 (enforced by a pinned CI job, not just declared),
published to crates.io. Read the root `CLAUDE.md` first for the cross-language
invariant and architecture.

**Status:** Perlin noise is complete — single-octave and fractal generators in
1D/2D/3D, weighted and independent octaves, one-shots, region sampling and
`to_unit_range` — and bit-for-bit identical to the TypeScript and Python
packages. `1.0.0` is prepared but not released yet (its `CHANGELOG.md` entry is
"Unreleased": date it when tagging).

## Commands (run from `packages/rust`)

```sh
cargo test                          # unit, conformance, integration + doc tests
cargo fmt                           # format; fmt --check in CI
cargo clippy --all-targets          # lint; CI adds -D warnings
cargo build --release               # build
cargo publish --dry-run             # what the snapshot job verifies
cargo run --example generate_images # render a fractal field to a PNG
UPDATE_SNAPSHOTS=1 cargo test --test perlin_image   # refresh the image snapshots
```

**Stale library after a dry-run.** `cargo publish --dry-run` verifies the
packaged copy (`target/package/…`) in the same `target/`, and its build can
shadow the real library's fingerprint: the integration tests and doctests then
link a library that ignores your edits to `src/` (`no method named …` on code
that is plainly there). `cargo clean -p noise-algorithms` fixes it.

## Layout

**Module files:** a module with children is `foo.rs` next to a `foo/` directory
holding them — never `foo/mod.rs`. Enforced by `clippy::mod_module_files` in
`Cargo.toml`'s `[lints.clippy]`, which CI's `-D warnings` turns into a hard
failure. (This is the edition-2018 layout, not something new in 2024; `mod.rs`
is the 2015 legacy.)

- `src/lib.rs` — crate root: module wiring and the public re-exports. Everything
  shared is re-exported at the root; Perlin lives in `pub mod perlin_noise`, the
  counterpart of the TypeScript `./perlin-noise` entry point.
- `src/noise_generator.rs` — `Seed` (integer or string → `u32`) and the
  `NoiseGenerator{1,2,3}D` traits (one octave).
- `src/fractal_noise_generator.rs` — the `FractalNoiseGenerator{1,2,3}D` marker
  traits, `FractalOptionsError`, the crate-private `OctavePlan` (per-octave
  weight/frequency/amplitude + divisor, built once) and the generic fBm engine.
- `src/octave_sources.rs` — crate-private: the source and offset of each octave,
  `Shared` or `Independent` (an enum, where TS/Python keep a flag + arrays).
- `src/perlin_noise.rs` + `src/perlin_noise/` — `FractalPerlinOptions`, the
  crate-private `PerlinNoise` trait (normalisation, `scaled`, generic octave),
  `perlin_noise_{1,2,3}d.rs` (`PerlinNoise{D}` + `perlin_{d}` + region one-shot),
  `fractal_perlin_noise_{1,2,3}d.rs` (`FractalPerlinNoise{D}` +
  `fractal_perlin_{d}` + region one-shot), and `octave_agreement.rs` (test-only).
- `src/sampling.rs` — `LineRegion`/`GridRegion`/`VolumeRegion` +
  `sample_line`/`sample_grid`/`sample_volume`.
- `src/output_range.rs` — `to_unit_range`.
- `src/utils.rs` + `src/utils/` — private helpers; `mod utils;` has no `pub`, so
  nothing there can leak out of the crate. Items are `pub(crate)`: `UNIT`,
  `fade`/`lerp`, `Xorshift32`/`fnv1a32`, `build_permutation`, `lattice_cell`.
- `tests/perlin_noise.rs` — the cross-language conformance vectors.
  `tests/sampling.rs` — sampling + region one-shots. `tests/perlin_image.rs` —
  PNG snapshots (`tests/snapshots/`, rendered copies in the gitignored
  `tests/output/`).
- `examples/generate_images.rs` — the counterpart of the Python example.

## Conventions & gotchas

- **Unit tests live in the file they test** (`#[cfg(test)] mod tests`), not in
  `tests/` — the latter only sees the public API, so it can never reach `utils`
  or the generic engines. Reserve `tests/` for conformance and integration.
- **Naming:** homogeneous with the other packages, only the casing changes —
  types stay `PerlinNoise2D`, free functions become `perlin_2d` (snake_case, as
  in Python).
- **Single-octave generators take the seed directly** (`PerlinNoise2D::new(42)`,
  `perlin_2d(x, y, "my-world")`): their options object would hold nothing else.
  `Default` is seed `0`.
- **Fractal options** are `FractalPerlinOptions`, built as
  `FractalPerlinOptions::default().with_seed(42).with_octaves(6)`; same field
  names and defaults as elsewhere (`seed = 0`, `octaves = None` → 4,
  `lacunarity = 2`, `persistence = 0.5`, `frequency = 0.01`, `amplitudes = None`,
  `independent_octaves = false`). `octaves` is an `Option` because, as in Python,
  giving it *with* `amplitudes` is an error.
- **`FractalPerlinOptions` is `#[non_exhaustive]` — keep it that way.** Without
  it, adding a field is a semver *major* (it breaks any struct literal or pattern
  naming every field), and TS/Python add options in minors (1.1.0 did). The cost:
  no struct literal outside the crate, not even with `..Default::default()`
  (E0639) — hence one `with_*` method per field, which a new option must add too.
  The fields stay `pub` (readable, assignable on an owned value). A
  `compile_fail` doctest on the struct pins the attribute. The `*Region` structs
  are deliberately left exhaustive: a region is unlikely to grow a field.
- **Errors:** what TS throws (`RangeError`) and Python raises (`ValueError`) is a
  `Result<_, FractalOptionsError>` here, from the fractal constructors and every
  fractal one-shot — the `with_*` methods check nothing. `with_octaves(0)` is
  refused too (`ZeroOctaves`) — the other packages divide by zero instead; it is
  the one deliberate divergence.
- **`noise` is an inherent method _and_ a trait method.** The inherent one holds
  the code, so callers need no trait import; the `NoiseGenerator{D}D` impl
  delegates to it, for generic code and trait objects.
- **Seed** is `number | string` elsewhere; here every integer type and
  `&str`/`String` convert `Into<Seed>`. Integers wrap modulo 2³² (`as u32`), as
  `>>> 0` / `& 0xFFFFFFFF` do; strings go through FNV-1a.
- **The generic engines are compiled for the tests only** (`#[cfg(test)]`):
  `PerlinNoise::{permutation, gradient, octave}`, `FractalNoiseGenerator` and the
  plan's `frequency`/`lacunarity`/`persistence`. Nothing in the library calls
  them, and `dead_code` + CI's `-D warnings` would fail the build otherwise. A
  new dimension or gradient set that wants them lifts the `cfg`.
  `octave_agreement.rs` pins the unrolled paths to them bit-for-bit.
- **f64 determinism** — the invariant that must not break:
  - `UNIT` must be the f64 that `1.0 / 2f64.sqrt()` computes, never
    `std::f64::consts::FRAC_1_SQRT_2` (one ULP above). It is spelled as a literal
    so it can be `const`, and a test asserts it equals the computed value.
    `SQRT_2`, on the other hand, *is* `2f64.sqrt()` — also asserted.
  - No FMA fusion (`mul_add`), and keep the **order of operations** identical to
    the TS and Python sources — reassociating a sum changes the last bits.
  - **Lattice cells go through `lattice_cell`, never `floor as i64 & 255`.**
    Rust's float-to-int casts *saturate*: past 2⁶³ the cast pins to `i64::MAX`
    and the cell comes out 255 where JS and Python give 0.
  - 32-bit PRNG state: use `u32` with wrapping arithmetic (`wrapping_mul`) to
    match the masked JS/Python integer ops.
  - Don't swap `(value + 1.0) / 2.0` for `f64::midpoint` (different
    arithmetic), nor `clamp` for an `f64::max`/`f64::min` pair (they swallow the
    `NaN` that JS's `Math.max`/`Math.min` propagate).
- **Conformance:** the golden vectors are the exact same numeric literals as
  `packages/typescript/tests/perlin-noise.spec.ts` and
  `packages/python/tests/test_perlin.py`, compared with `to_bits()` (which, like
  TS's `toBe`, tells `0.0` from `-0.0`). Copy them verbatim, with their hex bits;
  do not regenerate them from the Rust implementation.
- **Image snapshots** are the Python package's grayscale PNGs: the three packages
  draw the same pixels. The renderers port the TypeScript ones operation for
  operation (`f64::round` = `Math.round` for these non-negative values). `png` is
  a dev-dependency only.
- **Releasing**, as for TS/Python: a `chore(release): prepare rust X.Y.Z` commit
  sets the version in `Cargo.toml` + `Cargo.lock` (`cargo set-version X.Y.Z`, or
  edit and `cargo build`) and dates the `CHANGELOG.md` entry; then the
  `rust-vX.Y.Z` tag, from which CI runs `cargo publish`. CI re-applies the tag's
  version with `cargo set-version` — a no-op when they agree, but it **refuses
  to go down**: a `rust-v1.1.0-rc.1` tag on a tree already at `1.1.0` fails the
  release. For an rc, commit the rc version itself. Once a version is on
  crates.io, `main`'s snapshot `cargo publish --dry-run` only warns that it
  exists.
