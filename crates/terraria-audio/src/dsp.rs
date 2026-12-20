//! Small DSP chain used by the mixer.
//!
//! XGS DSP parameters are parsed separately. Their numeric `type` values do
//! not have a verified mapping to these effects yet, so the chain is driven by
//! explicit effect construction rather than guessed parameter semantics.

/// One-pole low-pass filter.
#[derive(Debug, Clone)]
pub struct LowPass {
    alpha: f32,
    state: Vec<f32>,
}

impl LowPass {
    /// Creates a filter at `cutoff_hz`.
    #[must_use]
    pub fn new(cutoff_hz: f32, sample_rate: f32, channels: u16) -> Self {
        let cutoff = cutoff_hz.clamp(20.0, sample_rate.max(40.0) / 2.0);
        let dt = 1.0 / sample_rate.max(1.0);
        let rc = 1.0 / (std::f32::consts::TAU * cutoff);
        let alpha = dt / (rc + dt);
        Self {
            alpha,
            state: vec![0.0; usize::from(channels.max(1))],
        }
    }

    /// Processes interleaved samples in place.
    pub fn process(&mut self, buffer: &mut [f32], channels: u16) {
        let channels = usize::from(channels.max(1));
        for frame in buffer.chunks_mut(channels) {
            for (channel, sample) in frame.iter_mut().enumerate() {
                if let Some(state) = self.state.get_mut(channel) {
                    *state += self.alpha * (*sample - *state);
                    *sample = *state;
                }
            }
        }
    }
}

/// Feedback echo.
#[derive(Debug, Clone)]
pub struct Echo {
    buffer: Vec<f32>,
    position: usize,
    feedback: f32,
    mix: f32,
}

impl Echo {
    /// Creates an echo of `delay_frames` frames.
    #[must_use]
    pub fn new(delay_frames: usize, feedback: f32, mix: f32, channels: u16) -> Self {
        let channels = usize::from(channels.max(1));
        Self {
            buffer: vec![0.0; delay_frames.saturating_mul(channels)],
            position: 0,
            feedback: feedback.clamp(0.0, 0.95),
            mix: mix.clamp(0.0, 1.0),
        }
    }

    /// Processes interleaved samples in place.
    pub fn process(&mut self, buffer: &mut [f32]) {
        if self.buffer.is_empty() {
            return;
        }
        for sample in buffer {
            let delayed = self.buffer[self.position];
            self.buffer[self.position] = *sample + delayed * self.feedback;
            *sample = *sample * (1.0 - self.mix) + delayed * self.mix;
            self.position = (self.position + 1) % self.buffer.len();
        }
    }
}

/// Concrete effect in a chain.
#[derive(Debug, Clone)]
pub enum DspEffect {
    /// Low-pass filter.
    LowPass(LowPass),
    /// Feedback echo.
    Echo(Echo),
}

impl DspEffect {
    fn process(&mut self, buffer: &mut [f32], channels: u16) {
        match self {
            Self::LowPass(filter) => filter.process(buffer, channels),
            Self::Echo(echo) => echo.process(buffer),
        }
    }
}

/// Ordered effect chain.
#[derive(Debug, Clone, Default)]
pub struct DspChain {
    effects: Vec<DspEffect>,
}

impl DspChain {
    /// Creates an empty chain.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends an effect.
    pub fn push(&mut self, effect: DspEffect) {
        self.effects.push(effect);
    }

    /// Number of effects.
    #[must_use]
    pub fn len(&self) -> usize {
        self.effects.len()
    }

    /// Whether the chain is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.effects.is_empty()
    }

    /// Processes interleaved samples through every effect in order.
    pub fn process(&mut self, buffer: &mut [f32], channels: u16) {
        for effect in &mut self.effects {
            effect.process(buffer, channels);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_pass_reduces_a_high_frequency_signal() {
        let mut filter = LowPass::new(100.0, 44_100.0, 1);
        let mut buffer = [1.0f32, -1.0].repeat(100);
        let peak_before = buffer.iter().fold(0.0f32, |a, b| a.max((*b).abs()));
        filter.process(&mut buffer, 1);
        let peak_after = buffer.iter().fold(0.0f32, |a, b| a.max((*b).abs()));
        assert!(peak_after < peak_before);
    }

    #[test]
    fn echo_repeats_an_impulse() {
        let mut echo = Echo::new(2, 0.5, 1.0, 1);
        let mut buffer = vec![0.0; 6];
        buffer[0] = 1.0;
        echo.process(&mut buffer);
        assert_eq!(buffer[0], 0.0);
        assert_eq!(buffer[2], 1.0);
        assert_eq!(buffer[4], 0.5);
    }

    #[test]
    fn empty_chain_is_a_no_op() {
        let mut chain = DspChain::new();
        let mut buffer = [1.0, 2.0];
        chain.process(&mut buffer, 1);
        assert_eq!(buffer, [1.0, 2.0]);
    }

    #[test]
    fn effects_run_in_order() {
        let mut chain = DspChain::new();
        chain.push(DspEffect::Echo(Echo::new(1, 0.0, 1.0, 1)));
        chain.push(DspEffect::LowPass(LowPass::new(20.0, 44_100.0, 1)));
        assert_eq!(chain.len(), 2);
        let mut buffer = vec![1.0, 0.0, 0.0];
        chain.process(&mut buffer, 1);
        assert!(buffer[1] > 0.0);
    }
}
