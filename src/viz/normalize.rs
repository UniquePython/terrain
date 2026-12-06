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

        if value > max {
            max = value;
        }

        if value < min {
            min = value;
        }
    }

    let byte = if min == max {
        u8::MAX / 2
    } else {
        
    };

    todo!()
}
