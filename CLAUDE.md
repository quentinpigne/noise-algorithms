# CLAUDE.md — noise-algorithms

Polyglot monorepo: the same noise algorithms implemented as idiomatic, **independently
versioned** libraries, one per language under `packages/<lang>`. Currently
TypeScript (npm), Python (PyPI) and Rust (crates.io — complete, first release
pending).

Per-package dev details live in `packages/<lang>/CLAUDE.md`. This file covers what
is true across the whole repo.

## ⚠️ The one invariant that must never break

**The same seed must produce the same field, bit-for-bit, in every language.**
This is a headline guarantee, locked by **shared conformance vectors** duplicated
in each test suite (`perlin-noise.spec.ts` ↔ `test_perlin.py` ↔
`tests/perlin_noise.rs`) — the exact same numeric literals in all three, asserted
with `toBe` / `==` / `to_bits()` and never a tolerance, because a tolerance cannot
express a bit-for-bit invariant. The image snapshots agree too: the three
packages render the same pixels.

The shared, portable spec (all designed to be reproducible with 32-bit integer
ops and standard IEEE-754 `f64`):

- **PRNG**: `xorshift32` (masked 32-bit int ops).
- **String seeds**: hashed to a `uint32` with **FNV-1a** over UTF-8 bytes.
- **Permutation**: Fisher-Yates with integer-modulo index, seeded by xorshift32.
- **Gradients**: 2D `hash & 7` (8 vectors); 3D `hash & 15` (16-entry table = 12
  edges + 4 balanced duplicates, avoids the `% 12` modulo bias). Unit-length.
- **Normalization**: each octave × per-dimension factor (`[2, √2, √2]`) then
  clamped, so output fills `[-1, 1]`.
- **Independent octaves**: the seed drives xorshift32; per octave, one draw
  seeds its permutation, then three draws give the x, y, z offsets
  (`draw / 2³² × 256`) — three in every dimension. Weighted octaves divide by
  the sum of `amplitude × |weight|`, skipping zero weights in both sums.
- **`fade` / `lerp`**, the octave's corner/reduction arithmetic, and the fractal
  loop — identical **order of operations**. The *shape* of the code is not
  normative: every package unrolls both per dimension for speed (see below), and
  the unrolled and generic forms agree bit-for-bit.
- **Lattice cell**: `floor(c) & 255`, i.e. the floor modulo 256 in two's
  complement, for **every** finite coordinate — JavaScript gets there by wrapping
  modulo 2³², Python with unbounded integers.

**Unrolled in every package.** Each writes the octave and the fractal loop out
per dimension rather than driving them with the dimension-agnostic engine. A
generic engine carries coordinates, corner offsets and intermediate reductions in
arrays — sixteen allocations per 3D call — which cost eleven times the arithmetic
it performed in TypeScript and a little over three times in Python. Same
operations, same order, same values; only the allocations are gone. Likewise,
the unrolled fractal loops read each octave's frequency and amplitude, and the
divisor, from a plan the constructor builds with the generic loop's running
products, in its order — the same bits, computed once instead of per call.

**The generic engines stay**, in every language: they are the extension point a
new dimension or gradient set builds on, and they are also the executable
specification — `octave-agreement.spec.ts`, `test_octave_agreement.py` and
`src/perlin_noise/octave_agreement.rs` pin the unrolled path to the generic one
**bit-for-bit**, so the two cannot drift. Two implementations of the same maths is
precisely what this invariant cannot survive unguarded, and there are now six.
(In Rust they are crate-private and compiled for the tests only — see
`packages/rust/CLAUDE.md`.)

**`gradient` / `_gradient` and `sample` / `_sample` on the bundled dimensions no
longer feed `noise`** — they feed the generic engine, which is to say the
agreement tests. Overriding them on `PerlinNoise3D` or `FractalPerlinNoise3D` is
silently ignored. A new gradient set derives the abstract `PerlinNoise` and
implements `noise` alongside it.

If you touch ANY of the above, you must: mirror it in **every** package, keep the
op-order identical (f64 determinism), regenerate the golden vectors + integration
snapshots, and re-confirm cross-language identity. When porting to a new language,
watch the subtle traps — e.g. `UNIT = 1.0 / sqrt(2)` must be **computed**, not a
built-in `FRAC_1_SQRT_2`-style constant (they can differ by an ULP); no FMA
fusion; and `floor & 255` must not go through a **saturating** float-to-int cast
(Rust's `as i64` pins to `i64::MAX` past 2⁶³, where the true cell is 0). A
throwaway conformance spike (reimplement PRNG + FNV + one noise value,
assert the golden vectors) is the recommended way to validate a new port.

## Architecture (shared model)

Two abstract concepts, each with three per-dimension interfaces:

- `NoiseGenerator` (+ `NoiseGenerator{1,2,3}D`) — generate a single octave.
- `FractalNoiseGenerator` (+ `FractalNoiseGenerator{1,2,3}D`) — stack octaves
  (fBm). **Fractal is a technique, not an algorithm**: the octave-stacking engine
  is generic/internal; only per-algorithm classes (`FractalPerlinNoise{D}`) are
  concrete.

Rust has no inheritance: there, the dimension interfaces are public traits, the
abstract bases become crate-private traits (`PerlinNoise`, `FractalNoiseGenerator`)
and the seed a `Seed` type.

Each algorithm exposes, per dimension, a **class** (reuse) and a one-shot
**function**, in single-octave and fractal flavours (e.g. `PerlinNoise2D` /
`perlin2D`, `FractalPerlinNoise2D` / `fractalPerlin2D`). Region sampling
(`sampleLine`/`Grid`/`Volume` + per-algo one-shots) turns any generator into a
curve/image/volume. `toUnitRange` remaps `[-1, 1]` → `[0, 1]`.

Conventions: seed is `number | string` (default `0`); output is `[-1, 1]`; the API
is idiomatic per language (TS options object, Python keyword-only, Rust
`#[non_exhaustive]` options struct + `with_*` methods) but the **names are
homogeneous** (only casing differs).

Adding a new algorithm → follow the same 4-entry-per-dimension shape, keep names
homogeneous across packages, and add conformance vectors.

## Releasing

- **Independent cycles per package.** Trigger = package-scoped git tags:
  `typescript-v1.2.3`, `python-v1.0.0`, `rust-v1.0.0` (`-rc`/`rc` suffix →
  pre-release channel).
- CI (`.github/workflows/release.yml`) does install → test → build → **set version
  from the tag** → publish (npm + GitHub Packages; PyPI and crates.io via OIDC
  trusted publishing). `snapshot.yml` publishes dev pre-releases on every push to
  `main` — except Rust, which has no test registry and only runs
  `cargo publish --dry-run`.
- Prerequisites: `NPM_TOKEN` secret; a PyPI trusted publisher (pending publisher
  for the first release); for crates.io, the very first publish is manual (API
  token), then a trusted publisher is configured on the crate.

## Docs map

- Users: root `README.md` + `packages/<lang>/README.md`.
- How Perlin works & is implemented (1D→ND, hashing, fade, fBm, normalization,
  cross-language notes): `docs/PERLIN_NOISE.md`.
- Contributing / commit conventions: `CONTRIBUTING.md`.
- `API_CHANGE.md` (untracked, local): analysis of API-stability motifs that were
  hardened before 1.0.0 — historical rationale, not part of the release.
