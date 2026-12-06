use crate::noise::NoiseSource;

pub struct Scaled<N: NoiseSource> {
    inner: N,
    scale_x: f64,
    scale_y: f64,
}

impl<N: NoiseSource> Scaled<N> {
    pub const fn new(inner: N, scale_x: f64, scale_y: f64) -> Self {
        assert!(
            scale_x.is_finite(),
            "scaling along x must be a finite value"
        );
        assert!(
            scale_y.is_finite(),
            "scaling along y must be a finite value"
        );

        Self {
            inner,
            scale_x,
            scale_y,
        }
    }

    pub const fn uniform(inner: N, scale: f64) -> Self {
        Self::new(inner, scale, scale)
    }
}

impl<N: NoiseSource> NoiseSource for Scaled<N> {
    fn sample(&self, x: f64, y: f64) -> f64 {
        self.inner.sample(x / self.scale_x, y / self.scale_y)
    }
}
