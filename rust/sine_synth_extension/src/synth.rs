use std::f64::consts::TAU;

pub struct SineSynthCore {
    sample_rate: f64,
    phase: f64,
    phase_step: f64,
    gain: f64,

    attack_samples: i64,
    release_samples: i64,
    attack_left: i64,
    sustain_left: i64,
    release_left: i64,
    release_started: bool,
}

impl SineSynthCore {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            sample_rate,
            phase: 0.0,
            phase_step: 0.0,
            gain: 0.2,
            attack_samples: (0.015 * sample_rate) as i64,
            release_samples: (0.150 * sample_rate) as i64,
            attack_left: 0,
            sustain_left: 0,
            release_left: 0,
            release_started: true,
        }
    }

    /// Start a sine note. MIDI note 69 is A4 (440 Hz).
    pub fn note_on(&mut self, midi_note: i32, duration_seconds: f64) {
        let frequency = 440.0 * 2.0_f64.powf((midi_note as f64 - 69.0) / 12.0);

        self.phase_step = TAU * frequency / self.sample_rate;
        self.attack_left = self.attack_samples.max(1);
        self.sustain_left =
            (duration_seconds.max(0.0) * self.sample_rate) as i64;
        self.release_left = 0;
        self.release_started = false;
    }

    /// Generate a block of stereo frames.
    pub fn render_block(&mut self, frame_count: usize) -> Vec<(f32, f32)> {
        let mut block = Vec::with_capacity(frame_count);

        for _ in 0..frame_count {
            let envelope = if self.attack_left > 0 {
                let progress =
                    1.0 - self.attack_left as f64 / self.attack_samples.max(1) as f64;
                self.attack_left -= 1;
                0.5 - 0.5 * (std::f64::consts::PI * progress).cos()
            } else if self.sustain_left > 0 {
                self.sustain_left -= 1;
                1.0
            } else if !self.release_started {
                self.release_started = true;
                self.release_left = self.release_samples.max(1);
                1.0
            } else if self.release_left > 0 {
                let progress =
                    1.0 - self.release_left as f64 / self.release_samples.max(1) as f64;
                self.release_left -= 1;
                0.5 + 0.5 * (std::f64::consts::PI * progress).cos()
            } else {
                0.0
            };

            let sample = if envelope > 0.0 {
                let value = (self.phase.sin() * self.gain * envelope) as f32;
                self.phase = (self.phase + self.phase_step) % TAU;
                value
            } else {
                0.0
            };

            block.push((sample, sample));
        }

        block
    }
}