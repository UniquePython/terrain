use crate::grid::Grid;

pub(crate) fn normalize_to_u8(grid: &Grid<f64>) -> Grid<u8> {
    let mut max = f64::NEG_INFINITY;
    let mut min = f64::INFINITY;
    for (idx, &value) in grid.iter() {
        let x = idx.x();
        let y = idx.y();
        assert!(
            value.is_finite(),
            "grid contains non-finite value at ({x},{y})"
        );

        max = max.max(value);
        min = min.min(value);
    }

    let range = max - min;

    Grid::from_fn(grid.width(), grid.height(), |idx| {
        if range == 0.0 {
            u8::MAX / 2
        } else {
            let t = (grid[idx] - min) / range;
            (t * u8::MAX as f64).round() as u8
        }
    })
}
