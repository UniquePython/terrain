use crate::noise::NoiseSource;
use crate::splitmix64::{INV_2_POWER_53, splitmix64};

fn hash_lattice_point(seed: u64, lattice_x: i64, lattice_y: i64) -> u64 {
    let mut state = seed;
    state = splitmix64(state ^ lattice_x as u64);
    state = splitmix64(state ^ lattice_y as u64);
    state
}

fn hash_to_signed_f64(bits: u64) -> f64 {
    let unit = (bits >> 11) as f64 * INV_2_POWER_53; // [0, 1)
    unit * 2.0 - 1.0 // [-1, 1)
}

fn smoothstep(t: f64) -> f64 {
    (t * t) * (3.0 - 2.0 * t)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub struct ValueNoise {
    seed: u64,
}

impl ValueNoise {
    pub const fn new(seed: u64) -> Self {
        Self { seed }
    }
}

impl NoiseSource for ValueNoise {
    fn sample(&self, x: f64, y: f64) -> f64 {
        assert!(x.is_finite(), "x coordinate must be a finite value");
        assert!(y.is_finite(), "y coordinate must be a finite value");

        let xf = x.floor();
        let yf = y.floor();

        assert!(
            xf >= i64::MIN as f64 && xf < 2_f64.powi(63),
            "x coordinate out of range"
        );
        assert!(
            yf >= i64::MIN as f64 && yf < 2_f64.powi(63),
            "y coordinate out of range"
        );

        let x0 = xf as i64;
        let y0 = yf as i64;
        let x1 = x0.checked_add(1).expect("x coordinate too large");
        let y1 = y0.checked_add(1).expect("y coordinate too large");

        let fx = smoothstep(x - x0 as f64);
        let fy = smoothstep(y - y0 as f64);

        let v00 = hash_to_signed_f64(hash_lattice_point(self.seed, x0, y0));
        let v01 = hash_to_signed_f64(hash_lattice_point(self.seed, x0, y1));
        let v10 = hash_to_signed_f64(hash_lattice_point(self.seed, x1, y0));
        let v11 = hash_to_signed_f64(hash_lattice_point(self.seed, x1, y1));

        let top = lerp(v00, v10, fx);
        let bottom = lerp(v01, v11, fx);

        lerp(top, bottom, fy)
    }
}
