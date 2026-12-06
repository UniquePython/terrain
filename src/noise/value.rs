use crate::splitmix64::splitmix64;

fn hash_lattice_point(seed: u64, lattice_x: i64, lattice_y: i64) -> u64 {
    let mut state = seed;
    state = splitmix64(state ^ lattice_x as u64);
    state = splitmix64(state ^ lattice_y as u64);
    state
}
