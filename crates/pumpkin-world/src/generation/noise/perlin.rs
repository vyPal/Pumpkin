use pumpkin_util::{
    noise::perlin::{Noise, NormalNoise},
    random::RandomImpl,
};

pub struct DoublePerlinNoiseSampler {
    noise: NormalNoise,
}

impl DoublePerlinNoiseSampler {
    #[must_use]
    pub const fn max_value(&self) -> f32 {
        self.noise.max_value()
    }

    pub fn new(
        rand: &mut impl RandomImpl,
        first_octave: i32,
        amplitudes: &[f64],
        legacy: bool,
    ) -> Self {
        Self {
            noise: NormalNoise::new(rand, first_octave, amplitudes, legacy),
        }
    }

    #[inline]
    #[must_use]
    pub fn sample(&self, x: f64, y: f64, z: f64) -> f32 {
        self.noise.get(x, y, z)
    }
}
