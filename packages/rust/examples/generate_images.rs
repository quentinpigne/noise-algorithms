//! Render a 2D fractal Perlin noise field to a grayscale PNG.
//!
//! ```sh
//! cargo run --example generate_images                   # writes perlin-noise-2d.png
//! cargo run --example generate_images -- out/field.png  # or wherever you like
//! ```
//!
//! The counterpart of the Python package's `examples/generate_images.py`, with
//! the same settings. `png` is a dev-dependency: the crate itself has none.

use std::error::Error;
use std::fs::File;
use std::io::BufWriter;

use noise_algorithms::perlin_noise::{FractalPerlinOptions, fractal_perlin_grid};
use noise_algorithms::{GridRegion, to_unit_range};

const SIZE: usize = 512;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "perlin-noise-2d.png".to_owned());

    let field = fractal_perlin_grid(
        &FractalPerlinOptions {
            seed: 0.into(),
            frequency: 1.0 / 64.0,
            octaves: Some(6),
            lacunarity: 2.5,
            persistence: 0.2,
            ..Default::default()
        },
        &GridRegion {
            width: SIZE,
            height: SIZE,
            ..Default::default()
        },
    )?;

    // Noise lies in [-1, 1]; a gray byte wants [0, 255].
    let pixels: Vec<u8> = field
        .iter()
        .flatten()
        .map(|&value| (to_unit_range(value) * 255.0).round() as u8)
        .collect();

    let mut encoder = png::Encoder::new(
        BufWriter::new(File::create(&path)?),
        SIZE as u32,
        SIZE as u32,
    );
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&pixels)?;

    println!("Image saved to {path}");
    Ok(())
}
