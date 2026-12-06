const GAMMA: u64 = 0x9E3779B97F4A7C15;
const MUL1: u64 = 0xBF58476D1CE4E5B9;
const MUL2: u64 = 0x94D049BB133111EB;
const SHR1: u64 = 30;
const SHR2: u64 = 27;
const SHR3: u64 = 31;

pub(crate) const fn splitmix64(mut z: u64) -> u64 {
    z = (z ^ (z >> SHR1)).wrapping_mul(MUL1);
    z = (z ^ (z >> SHR2)).wrapping_mul(MUL2);
    z ^ (z >> SHR3)
}

pub(crate) fn derive_seed(master_seed: u64, label: &str) -> u64 {
    let mut state = master_seed;
    for &byte in label.as_bytes() {
        state = splitmix64(state ^ byte as u64);
    }
    state
}

pub(crate) struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub(crate) const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub(crate) const fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GAMMA);
        splitmix64(self.state)
    }
}

pub(crate) const INV_2_POWER_53: f64 = 1.0 / (1u64 << 53) as f64;

impl SplitMix64 {
    pub(crate) const fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * INV_2_POWER_53
    }

    pub(crate) const fn next_u64_upto(&mut self, n: u64) -> u64 {
        assert!(n != 0, "upper bound must not be 0");
        self.next_u64() % n // Bias is neglible for my use case
    }
}
