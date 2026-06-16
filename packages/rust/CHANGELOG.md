# Changelog

All notable changes to the `noise-algorithms` Rust crate are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - Unreleased

### Added

- Initial Cargo crate scaffolding for the pure-Rust port of the library: package
  metadata for crates.io, an `src/` layout and the `NoiseGenerator{1,2,3}D` traits
  describing the generator contract (mirroring the TypeScript interfaces and the
  Python protocols).
- CI integration (`cargo fmt --check`, `cargo clippy`, `cargo test`,
  `cargo build`), a snapshot job that verifies packaging with
  `cargo publish --dry-run`, and a release job publishing to crates.io on
  `rust-v*` tags via OIDC trusted publishing.
