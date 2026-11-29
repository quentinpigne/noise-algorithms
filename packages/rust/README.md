# noise-algorithms (Rust)

A collection of noise generation algorithms in **pure Rust** (no runtime
dependencies, no `unsafe`). Part of the
[noise-algorithms](https://github.com/quentinpigne/noise-algorithms) monorepo —
and the same seed yields the same field, **bit for bit**, as the TypeScript and
Python packages.

## Preview

Perlin noise rendered through the crate's public API (`seed = 42`,
`frequency = 0.03`) — these are the snapshots the integration tests verify, and
the very same pixels the TypeScript and Python packages draw:

| 1D (signal graph) | 2D (field) | 3D (Swiss cheese cube) |
| :-: | :-: | :-: |
| ![1D](./tests/snapshots/perlin-noise-1d.png) | ![2D](./tests/snapshots/perlin-noise-2d.png) | ![3D](./tests/snapshots/perlin-noise-3d.png) |

## Installation

```sh
cargo add noise-algorithms
```

Requires Rust 1.85 or newer (edition 2024); no runtime dependencies.

## Usage

Every generator returns noise in the `[-1, 1]` interval. Each algorithm offers
four entry points per dimension — a **generator** (build it once, sample it many
times) and a one-shot **function** (builds a generator per call), in
**single-octave** and **fractal** flavours:

| | Generator | Function |
| --- | --- | --- |
| Single octave | `PerlinNoise2D::new(seed)` | `perlin_2d(x, y, seed)` |
| Fractal (fBm) | `FractalPerlinNoise2D::new(&options)` | `fractal_perlin_2d(x, y, &options)` |

```rust
use noise_algorithms::perlin_noise::{
    FractalPerlinNoise2D, FractalPerlinOptions, PerlinNoise2D, fractal_perlin_2d, perlin_2d,
};

// Single octave
let value = PerlinNoise2D::new(42).noise(12.0, 7.0);
let value = perlin_2d(12.0, 7.0, 42);

// Fractal (multi-octave): the options are validated, hence the `Result`
let options = FractalPerlinOptions::default().with_seed(42).with_octaves(6);
let value = FractalPerlinNoise2D::new(&options).unwrap().noise(12.0, 7.0);
let value = fractal_perlin_2d(12.0, 7.0, &options).unwrap();
```

A generator builds its permutation table once, so build one and reuse it when
generating many values (e.g. an image). Generators are plain data: `Clone`,
`Send` and `Sync`, so one can be shared across threads.

Fractal layering (fBm) is a **technique** for stacking octaves, not a noise
algorithm in itself: `FractalPerlinNoise2D` is the Perlin implementation of it.

### Seeds

A seed is anything that converts `Into<Seed>`: any integer, or a string — a
string is hashed to an integer (FNV-1a over its UTF-8 bytes), so named seeds like
`"my-world"` work too. Integers are taken modulo 2³², as the other packages do,
so `-1` and `u32::MAX` are the same seed. The default seed is `0`.

```rust
use noise_algorithms::perlin_noise::PerlinNoise3D;

let numbered = PerlinNoise3D::new(42);
let named = PerlinNoise3D::new("my-world");
```

### Fractal options

A single-octave generator takes only its seed. A fractal generator takes a
`FractalPerlinOptions`, whose fields and defaults are those of the other
packages. Start from `FractalPerlinOptions::default()` and set the ones you need
with its `with_*` methods, in any order:

```rust
use noise_algorithms::perlin_noise::FractalPerlinOptions;

let options = FractalPerlinOptions::default()
    .with_seed("my-world")
    .with_frequency(0.02)
    .with_octaves(6);
```

| Field | Set with | Default | Description |
| --- | --- | --- | --- |
| `seed` | `with_seed` | `0` | The seed (see above): an integer or a string. |
| `octaves` | `with_octaves` | `None` (4) | Number of noise layers summed together. |
| `lacunarity` | `with_lacunarity` | `2.0` | Frequency multiplier between successive octaves. |
| `persistence` | `with_persistence` | `0.5` | Amplitude multiplier between successive octaves. |
| `frequency` | `with_frequency` | `0.01` | Base frequency applied to the first octave. |
| `amplitudes` | `with_amplitudes` | `None` | Weight of each octave, on top of `persistence`; its length sets the number of octaves. |
| `independent_octaves` | `with_independent_octaves` | `false` | Give each octave its own permutation and coordinate offset. |

The fields are public, so you can read them, or change one on options you own
(`options.frequency = 0.05`). The struct is `#[non_exhaustive]`, though, so it
cannot be written as a struct literal: that is what lets a future option arrive
in a minor release instead of breaking your code.

**Weighted octaves.** `with_amplitudes([1.0, 1.0, 2.0, 2.0, 2.0, 1.0])` makes
octave `i` weigh `amplitudes[i] × persistence^i`, which lets a field favour a
band of scales instead of following the persistence curve alone. A zero skips
its octave. Its length is the number of octaves, so it is given instead of
`octaves`, never with it.

**Independent octaves.** By default every octave samples the same source, so
the layers share one lattice: they all cross zero at the origin and wherever
their lattices line up. With `with_independent_octaves(true)`, each octave draws
its own permutation and a coordinate offset from the seed — the choice for a
field you read against thresholds, where those shared zeros would show.

**Errors.** Options that cannot be honoured — `octaves` and `amplitudes`
together, zero octaves, an empty `amplitudes`, a non-finite or all-zero weight —
are refused with a `FractalOptionsError`, by the fractal constructors and by
every fractal one-shot. With the defaults nothing can fail, so
`FractalPerlinNoise2D::default()` returns the generator directly.

### Writing generic code

The `NoiseGenerator{1,2,3}D` traits describe the `noise` contract, and
`FractalNoiseGenerator{1,2,3}D` mark the generators that stack octaves. Every
generator also has `noise` as an inherent method, so calling it needs no trait
import; bring a trait into scope to write code over any generator, or to box
one:

```rust
use noise_algorithms::NoiseGenerator2D;
use noise_algorithms::perlin_noise::{FractalPerlinNoise2D, PerlinNoise2D};

fn average(generator: &impl NoiseGenerator2D) -> f64 {
    (0..100).map(|i| generator.noise(f64::from(i), 0.5)).sum::<f64>() / 100.0
}

let single = average(&PerlinNoise2D::new(42));
let fractal = average(&FractalPerlinNoise2D::default());

let boxed: Box<dyn NoiseGenerator2D> = Box::new(PerlinNoise2D::new(42));
```

### Sampling over a region

Most of the time you want a whole curve, image or volume rather than a single
value. The generic `sample_line` / `sample_grid` / `sample_volume` helpers take
_any_ generator (single-octave or fractal, or a `&dyn` trait object) and return
nested `Vec`s:

```rust
use noise_algorithms::perlin_noise::{FractalPerlinNoise2D, FractalPerlinOptions};
use noise_algorithms::{GridRegion, sample_grid};

let options = FractalPerlinOptions::default().with_seed(42).with_frequency(0.03);
let generator = FractalPerlinNoise2D::new(&options).unwrap();
let image = sample_grid(&generator, &GridRegion {
    width: 256,
    height: 256,
    ..Default::default()
}); // image[y][x] in [-1, 1]
```

- `sample_line(&generator, &LineRegion { count, .. })` → `Vec<f64>`
- `sample_grid(&generator, &GridRegion { width, height, .. })` → `Vec<Vec<f64>>` (`grid[y][x]`)
- `sample_volume(&generator, &VolumeRegion { width, height, depth, .. })` →
  `Vec<Vec<Vec<f64>>>` (`volume[z][y][x]`)

Each region also has an origin (`start` / `start_x` / `start_y` / `start_z`) and
a `step` — sample `i` maps to coordinate `start + i × step` (defaults: origin
`0`, step `1`).

For the common one-liner, one-shot region helpers build the generator and sample
it in a single call — `perlin_line` / `perlin_grid` / `perlin_volume` and their
`fractal_perlin_…` counterparts:

```rust
use noise_algorithms::GridRegion;
use noise_algorithms::perlin_noise::{FractalPerlinOptions, fractal_perlin_grid};

let image = fractal_perlin_grid(
    &FractalPerlinOptions::default().with_seed(42).with_frequency(0.03),
    &GridRegion { width: 256, height: 256, ..Default::default() },
)
.unwrap();
```

### Output range

Every generator outputs the full `[-1, 1]` range. Need `[0, 1]` instead (for a
grayscale image or heightmap)? Apply the `to_unit_range` helper to a value, or
map it over a sample:

```rust
use noise_algorithms::perlin_noise::{FractalPerlinOptions, fractal_perlin_grid};
use noise_algorithms::{GridRegion, to_unit_range};

let image = fractal_perlin_grid(
    &FractalPerlinOptions::default().with_seed(42).with_frequency(0.03),
    &GridRegion { width: 256, height: 256, ..Default::default() },
)
.unwrap();
let grayscale: Vec<Vec<f64>> = image
    .iter()
    .map(|row| row.iter().copied().map(to_unit_range).collect())
    .collect(); // values in [0, 1]
```

## Development

```sh
cargo test                          # unit, conformance, integration + doc tests
cargo fmt                           # format
cargo clippy --all-targets          # lint
cargo build --release               # build
```

Please make sure `cargo test`, `cargo fmt --check` and
`cargo clippy --all-targets -- -D warnings` pass before opening a pull request.

The integration test (`tests/perlin_image.rs`) renders the preview images above
and compares them pixel for pixel with `tests/snapshots/`; each rendering is also
written to `tests/output/`. If a change legitimately alters the output, refresh
the snapshots with `UPDATE_SNAPSHOTS=1 cargo test --test perlin_image` — and
since the three packages must agree, it then has to change everywhere.

### Generating a preview image

```sh
cargo run --example generate_images                   # writes perlin-noise-2d.png
cargo run --example generate_images -- out/field.png  # or wherever you like
```

## License

[MIT](./LICENSE)
