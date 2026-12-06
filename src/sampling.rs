use crate::grid::Grid;
use crate::noise::NoiseSource;

fn fill_from_noise<N: NoiseSource>(grid: &mut Grid<f64>, noise: &N) {
    for (idx, value) in grid.iter_mut() {
        *value = noise.sample(idx.x() as f64, idx.y() as f64);
    }
}
