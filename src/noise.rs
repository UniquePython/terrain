mod scaled;
mod value;

pub use scaled::Scaled;
pub use value::ValueNoise;

pub trait NoiseSource {
    /// Returns a value in [-1, 1].
    fn sample(&self, x: f64, y: f64) -> f64;
}
