use crate::grid::Grid;
use crate::noise::NoiseSource;

pub fn fill_from_noise<N: NoiseSource>(width: usize, height: usize, noise: &N) -> Grid<f64> {
    Grid::from_fn(width, height, |idx| {
        noise.sample(idx.x() as f64, idx.y() as f64)
    })
}
