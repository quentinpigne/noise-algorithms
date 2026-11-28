//! Region sampling, and the region one-shots built on it. Mirrors
//! `sampling.spec.ts` and `test_sampling.py`.

use noise_algorithms::perlin_noise::{
    FractalPerlinNoise1D, FractalPerlinNoise2D, FractalPerlinNoise3D, FractalPerlinOptions,
    PerlinNoise1D, PerlinNoise2D, PerlinNoise3D, fractal_perlin_grid, fractal_perlin_line,
    fractal_perlin_volume, perlin_grid, perlin_line, perlin_volume,
};
use noise_algorithms::{
    GridRegion, LineRegion, NoiseGenerator2D, VolumeRegion, sample_grid, sample_line, sample_volume,
};

mod sample_line {
    use super::*;

    #[test]
    fn returns_count_values_matching_noise_at_each_coordinate() {
        let generator = PerlinNoise1D::new(42);
        let line = sample_line(
            &generator,
            &LineRegion {
                count: 5,
                start: 2.0,
                step: 0.5,
            },
        );
        assert_eq!(line.len(), 5);
        for (i, value) in line.into_iter().enumerate() {
            assert_eq!(value, generator.noise(2.0 + i as f64 * 0.5));
        }
    }

    #[test]
    fn defaults_start_to_0_and_step_to_1() {
        let generator = PerlinNoise1D::new(7);
        let line = sample_line(
            &generator,
            &LineRegion {
                count: 3,
                ..Default::default()
            },
        );
        assert_eq!(
            line,
            [
                generator.noise(0.0),
                generator.noise(1.0),
                generator.noise(2.0)
            ]
        );
    }
}

mod sample_grid {
    use super::*;

    #[test]
    fn returns_a_height_by_width_grid_indexed_as_grid_y_x() {
        let generator = FractalPerlinNoise2D::new(&FractalPerlinOptions {
            seed: 42.into(),
            frequency: 0.05,
            ..Default::default()
        })
        .unwrap();
        let grid = sample_grid(
            &generator,
            &GridRegion {
                width: 3,
                height: 2,
                ..Default::default()
            },
        );
        assert_eq!(grid.len(), 2); // rows
        assert!(grid.iter().all(|row| row.len() == 3)); // columns
        for (y, row) in grid.iter().enumerate() {
            for (x, &value) in row.iter().enumerate() {
                assert_eq!(value, generator.noise(x as f64, y as f64));
            }
        }
    }

    #[test]
    fn honours_origin_and_step() {
        let generator = PerlinNoise2D::new(1);
        let grid = sample_grid(
            &generator,
            &GridRegion {
                width: 2,
                height: 2,
                start_x: 10.0,
                start_y: 20.0,
                step: 0.25,
            },
        );
        assert_eq!(grid[1][0], generator.noise(10.0, 20.25));
        assert_eq!(grid[0][1], generator.noise(10.25, 20.0));
    }

    #[test]
    fn accepts_a_trait_object() {
        let generator: &dyn NoiseGenerator2D = &PerlinNoise2D::new(1);
        let grid = sample_grid(
            generator,
            &GridRegion {
                width: 2,
                height: 1,
                ..Default::default()
            },
        );
        assert_eq!(
            grid,
            [[generator.noise(0.0, 0.0), generator.noise(1.0, 0.0)]]
        );
    }
}

mod sample_volume {
    use super::*;

    #[test]
    fn returns_a_depth_by_height_by_width_volume_indexed_as_volume_z_y_x() {
        let generator = PerlinNoise3D::new(42);
        let volume = sample_volume(
            &generator,
            &VolumeRegion {
                width: 2,
                height: 3,
                depth: 4,
                ..Default::default()
            },
        );
        assert_eq!(volume.len(), 4); // depth
        assert!(volume.iter().all(|plane| plane.len() == 3)); // height
        assert!(volume.iter().flatten().all(|row| row.len() == 2)); // width
        assert_eq!(volume[3][2][1], generator.noise(1.0, 2.0, 3.0));
    }
}

mod region_one_shots_match_building_a_generator_and_sampling_it {
    use super::*;

    #[test]
    fn perlin_line_is_sample_line_over_perlin_noise_1d() {
        let region = LineRegion {
            count: 4,
            step: 0.5,
            ..Default::default()
        };
        assert_eq!(
            perlin_line(7, &region),
            sample_line(&PerlinNoise1D::new(7), &region)
        );
    }

    #[test]
    fn perlin_grid_is_sample_grid_over_perlin_noise_2d() {
        let region = GridRegion {
            width: 3,
            height: 2,
            ..Default::default()
        };
        assert_eq!(
            perlin_grid(1, &region),
            sample_grid(&PerlinNoise2D::new(1), &region)
        );
    }

    #[test]
    fn perlin_volume_is_sample_volume_over_perlin_noise_3d() {
        let region = VolumeRegion {
            width: 2,
            height: 2,
            depth: 2,
            ..Default::default()
        };
        assert_eq!(
            perlin_volume(2, &region),
            sample_volume(&PerlinNoise3D::new(2), &region)
        );
    }

    #[test]
    fn fractal_perlin_line_is_sample_line_over_fractal_perlin_noise_1d() {
        let options = FractalPerlinOptions {
            seed: 7.into(),
            octaves: Some(3),
            ..Default::default()
        };
        let region = LineRegion {
            count: 5,
            ..Default::default()
        };
        assert_eq!(
            fractal_perlin_line(&options, &region).unwrap(),
            sample_line(&FractalPerlinNoise1D::new(&options).unwrap(), &region)
        );
    }

    #[test]
    fn fractal_perlin_grid_is_sample_grid_over_fractal_perlin_noise_2d() {
        let options = FractalPerlinOptions {
            seed: 42.into(),
            frequency: 0.05,
            ..Default::default()
        };
        let region = GridRegion {
            width: 4,
            height: 4,
            ..Default::default()
        };
        assert_eq!(
            fractal_perlin_grid(&options, &region).unwrap(),
            sample_grid(&FractalPerlinNoise2D::new(&options).unwrap(), &region)
        );
    }

    #[test]
    fn fractal_perlin_volume_is_sample_volume_over_fractal_perlin_noise_3d() {
        let options = FractalPerlinOptions {
            seed: 2.into(),
            ..Default::default()
        };
        let region = VolumeRegion {
            width: 2,
            height: 2,
            depth: 2,
            ..Default::default()
        };
        assert_eq!(
            fractal_perlin_volume(&options, &region).unwrap(),
            sample_volume(&FractalPerlinNoise3D::new(&options).unwrap(), &region)
        );
    }

    #[test]
    fn fractal_region_one_shots_refuse_invalid_options() {
        let options = FractalPerlinOptions {
            amplitudes: Some(vec![]),
            ..Default::default()
        };
        assert!(fractal_perlin_line(&options, &LineRegion::default()).is_err());
        assert!(fractal_perlin_grid(&options, &GridRegion::default()).is_err());
        assert!(fractal_perlin_volume(&options, &VolumeRegion::default()).is_err());
    }
}
