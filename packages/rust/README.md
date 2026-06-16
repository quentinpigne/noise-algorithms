# noise-algorithms (Rust)

A collection of noise generation algorithms in **pure Rust** (no runtime
dependencies). Part of the [noise-algorithms](https://github.com/quentinpigne/noise-algorithms)
monorepo.

> **Status:** the crate is being bootstrapped. It currently exposes the
> `NoiseGenerator{1,2,3}D` traits describing the generator contract; the Perlin
> noise generators are coming next.

## Installation

```sh
cargo add noise-algorithms
```

## Usage

The `NoiseGenerator{1,2,3}D` traits describe the `noise` contract: a single
octave sampled in the `[-1, 1]` interval. Stacking octaves (fBm) is a separate
concept — fractal generators will implement the `FractalNoiseGenerator{1,2,3}D`
traits, as in the TypeScript and Python packages.

```rust
use noise_algorithms::NoiseGenerator2D;

fn fill<G: NoiseGenerator2D>(generator: &G, width: usize, height: usize) {
    for y in 0..height {
        for x in 0..width {
            let _value = generator.noise(x as f64, y as f64); // in [-1, 1]
        }
    }
}
```

## Development

```sh
cargo test                          # tests
cargo fmt                           # format
cargo clippy --all-targets          # lint
cargo build --release               # build
```

Please make sure `cargo test`, `cargo fmt --check` and
`cargo clippy --all-targets -- -D warnings` pass before opening a pull request.

## License

[MIT](./LICENSE)
