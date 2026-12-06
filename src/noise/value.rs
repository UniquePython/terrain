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
