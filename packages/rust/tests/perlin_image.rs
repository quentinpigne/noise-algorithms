//! Integration test: render noise images through the public API and compare
//! them, pixel for pixel, with committed snapshots.
//!
//! Renderings: 1D as a line graph of the signal, 2D as a grayscale field, and
//! 3D as a "Swiss cheese" cube. They are the renderings of the TypeScript and
//! Python integration tests, operation for operation, and the snapshots are
//! the Python package's — the three packages draw the very same pixels, so
//! these images double as a cross-language check over whole fields.
//!
//! Every rendered image is written to `tests/output/` for inspection. Refresh
//! the snapshots with `UPDATE_SNAPSHOTS=1 cargo test --test perlin_image`, and
//! look at the result before committing it.

use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};

use noise_algorithms::perlin_noise::{
    FractalPerlinNoise1D, FractalPerlinNoise2D, FractalPerlinNoise3D, FractalPerlinOptions,
};

const SEED: u32 = 42;
const SCALE: f64 = 0.03;
const SIZE: usize = 256;

/// A grayscale image, one byte per pixel, row-major.
struct Gray {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Gray {
    fn filled(width: usize, height: usize, gray: u8) -> Self {
        Self {
            width,
            height,
            pixels: vec![gray; width * height],
        }
    }

    fn set(&mut self, x: usize, y: usize, gray: u8) {
        self.pixels[y * self.width + x] = gray;
    }
}

fn options() -> FractalPerlinOptions {
    FractalPerlinOptions {
        seed: SEED.into(),
        frequency: SCALE,
        ..Default::default()
    }
}

/// Map a noise value in [-1, 1] to a grayscale byte in [0, 255].
fn to_gray(value: f64) -> u8 {
    (((value + 1.0) / 2.0) * 255.0).floor().clamp(0.0, 255.0) as u8
}

/// 1D noise drawn as a line graph: x = position, y = noise value.
fn render_1d_graph(width: usize, height: usize) -> Gray {
    let perlin = FractalPerlinNoise1D::new(&options()).unwrap();
    let mut image = Gray::filled(width, height, 255); // white background

    let midline = height / 2;
    for x in 0..width {
        image.set(x, midline, 210); // zero axis
    }

    let bottom = (height - 1) as f64;
    let mut previous: Option<usize> = None;
    for x in 0..width {
        let value = perlin.noise(x as f64);
        // `round` breaks ties away from zero, which for these non-negative
        // values is JavaScript's `Math.round`.
        let y = ((1.0 - (value + 1.0) / 2.0) * bottom)
            .round()
            .clamp(0.0, bottom) as usize;
        let (lo, hi) = match previous {
            None => (y, y),
            Some(previous) => (previous.min(y), previous.max(y)),
        };
        for yy in lo..=hi {
            image.set(x, yy, 30); // dark curve
        }
        previous = Some(y);
    }

    image
}

/// 2D noise rendered as a grayscale field.
fn render_2d_field(size: usize) -> Gray {
    let perlin = FractalPerlinNoise2D::new(&options()).unwrap();
    let mut image = Gray::filled(size, size, 0);
    for y in 0..size {
        for x in 0..size {
            image.set(x, y, to_gray(perlin.noise(x as f64, y as f64)));
        }
    }
    image
}

/// Fill a convex quad (4 projected points) with a flat grayscale value.
fn fill_quad(image: &mut Gray, points: [[f64; 2]; 4], gray: u8) {
    let ys = points.map(|[_, y]| y);
    let y_min = ys
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min)
        .floor()
        .max(0.0) as usize;
    let y_max = ys
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max)
        .ceil()
        .min((image.height - 1) as f64) as usize;

    for y in y_min..=y_max {
        let at = y as f64;
        let mut xs = Vec::with_capacity(4);
        for edge in 0..4 {
            let [x1, y1] = points[edge];
            let [x2, y2] = points[(edge + 1) % 4];
            if (y1 <= at && at < y2) || (y2 <= at && at < y1) {
                xs.push(x1 + ((at - y1) / (y2 - y1)) * (x2 - x1));
            }
        }
        if xs.len() < 2 {
            continue;
        }
        let x_left = xs
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min)
            .round()
            .max(0.0) as usize;
        let x_right = xs
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max)
            .round()
            .min((image.width - 1) as f64) as usize;
        for x in x_left..=x_right {
            image.set(x, y, gray);
        }
    }
}

/// 3D noise shown as a "Swiss cheese" cube: the field is sampled on a voxel
/// grid, the densest ~60% of voxels are kept solid (the rest become holes),
/// and the exposed faces are drawn in isometric projection (painter's order,
/// shaded).
fn render_3d_cube(size: usize) -> Gray {
    const N: i64 = 24; // voxels per axis
    const STEP: f64 = 6.0; // noise-space distance between voxels
    const FILL: f64 = 0.6; // fraction of voxels kept solid
    const A: f64 = 4.0; // half tile width (px)
    const B: f64 = 2.0; // half tile height (px)
    const C: f64 = 4.0; // voxel height (px)
    const TOP: u8 = 215;
    const RIGHT: u8 = 120;
    const LEFT: u8 = 165;
    let origin_x = size as f64 / 2.0;
    let origin_y = size as f64 / 2.0;

    let perlin = FractalPerlinNoise3D::new(&options()).unwrap();
    let at = |i: i64, j: i64, k: i64| ((i * N + j) * N + k) as usize;
    let mut values = vec![0.0; (N * N * N) as usize];
    for i in 0..N {
        for j in 0..N {
            for k in 0..N {
                values[at(i, j, k)] =
                    perlin.noise(i as f64 * STEP, j as f64 * STEP, k as f64 * STEP);
            }
        }
    }

    let mut sorted = values.clone();
    sorted.sort_by(f64::total_cmp);
    let threshold = sorted[(FILL * values.len() as f64).floor() as usize];
    let solid = |i: i64, j: i64, k: i64| {
        (0..N).contains(&i)
            && (0..N).contains(&j)
            && (0..N).contains(&k)
            && values[at(i, j, k)] <= threshold
    };

    let project = |i: i64, j: i64, k: i64| {
        [
            origin_x + (i - j) as f64 * A,
            origin_y + (i + j) as f64 * B - k as f64 * C,
        ]
    };

    let mut image = Gray::filled(size, size, 255); // white background

    // Painter's algorithm: draw from the far corner to the near one. The sort
    // is stable, as JavaScript's and Python's are.
    let mut voxels = Vec::new();
    for i in 0..N {
        for j in 0..N {
            for k in 0..N {
                if solid(i, j, k) {
                    voxels.push((i, j, k));
                }
            }
        }
    }
    voxels.sort_by_key(|&(i, j, k)| i + j + k);

    for (i, j, k) in voxels {
        if !solid(i, j + 1, k) {
            let quad = [
                project(i, j + 1, k),
                project(i + 1, j + 1, k),
                project(i + 1, j + 1, k + 1),
                project(i, j + 1, k + 1),
            ];
            fill_quad(&mut image, quad, LEFT);
        }
        if !solid(i + 1, j, k) {
            let quad = [
                project(i + 1, j, k),
                project(i + 1, j + 1, k),
                project(i + 1, j + 1, k + 1),
                project(i + 1, j, k + 1),
            ];
            fill_quad(&mut image, quad, RIGHT);
        }
        if !solid(i, j, k + 1) {
            let quad = [
                project(i, j, k + 1),
                project(i + 1, j, k + 1),
                project(i + 1, j + 1, k + 1),
                project(i, j + 1, k + 1),
            ];
            fill_quad(&mut image, quad, TOP);
        }
    }

    image
}

fn write_png(path: &Path, image: &Gray) {
    let file = File::create(path).unwrap();
    let mut encoder = png::Encoder::new(file, image.width as u32, image.height as u32);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&image.pixels).unwrap();
}

/// Decode a PNG to one gray byte per pixel. The first channel stands for the
/// pixel, so a snapshot saved as RGB(A) — as the TypeScript package saves
/// them — reads the same as a grayscale one.
fn read_png(path: &Path) -> Gray {
    let mut decoder = png::Decoder::new(BufReader::new(File::open(path).unwrap()));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buffer).unwrap();
    assert_eq!(
        info.bit_depth,
        png::BitDepth::Eight,
        "{} is not 8-bit",
        path.display()
    );

    let samples = info.color_type.samples();
    Gray {
        width: info.width as usize,
        height: info.height as usize,
        pixels: buffer[..info.buffer_size()]
            .iter()
            .step_by(samples)
            .copied()
            .collect(),
    }
}

fn assert_matches_snapshot(name: &str, image: &Gray) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");

    // Always write the rendered image, so it can be inspected or diffed.
    let output = root.join("output");
    fs::create_dir_all(&output).unwrap();
    write_png(&output.join(name), image);

    // Refresh the snapshot on demand, or on the first run.
    let snapshot = root.join("snapshots").join(name);
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() || !snapshot.exists() {
        fs::create_dir_all(snapshot.parent().unwrap()).unwrap();
        write_png(&snapshot, image);
    }

    let expected = read_png(&snapshot);
    assert_eq!(
        (image.width, image.height),
        (expected.width, expected.height),
        "{name} has the wrong size"
    );
    let differing = image
        .pixels
        .iter()
        .zip(&expected.pixels)
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(
        differing,
        0,
        "{differing} pixels of {name} differ from the snapshot (rendered image written to {})",
        output.join(name).display()
    );
}

#[test]
fn matches_the_committed_1d_snapshot() {
    assert_matches_snapshot("perlin-noise-1d.png", &render_1d_graph(512, 256));
}

#[test]
fn matches_the_committed_2d_snapshot() {
    assert_matches_snapshot("perlin-noise-2d.png", &render_2d_field(SIZE));
}

#[test]
fn matches_the_committed_3d_snapshot() {
    assert_matches_snapshot("perlin-noise-3d.png", &render_3d_cube(SIZE));
}
