/// Pressure curve quantization and smoothing utilities.

/// Simple exponential moving average (EMA) low-pass filter.
/// Mimics the signal degradation of a long 1981 serial cable.
pub struct LowPassFilter {
    alpha: f32,
    state: f32,
}

impl LowPassFilter {
    pub fn new(alpha: f32) -> Self {
        Self { alpha, state: 0.0 }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        self.state = self.alpha * input + (1.0 - self.alpha) * self.state;
        self.state
    }

    pub fn reset(&mut self) {
        self.state = 0.0;
    }
}
