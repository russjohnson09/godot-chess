use hound::{SampleFormat, WavSpec, WavWriter};
use std::f64::consts::TAU;

// cargo run --bin sine_test
fn main() -> Result<(), Box<dyn std::error::Error>> {
    const SAMPLE_RATE: u32 = 44_100;
    const NOTE_SECONDS: f64 = 10.0;
    const ATTACK_SECONDS: f64 = 0.015;
    const RELEASE_SECONDS: f64 = 0.150;
    const GAIN: f64 = 0.2;

    let spec = WavSpec {
        channels: 2,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let mut writer = WavWriter::create("sine_test.wav", spec)?;

    let frequency = 440.0; // MIDI note 69
    let phase_step = TAU * frequency / SAMPLE_RATE as f64;
    let attack_samples = (ATTACK_SECONDS * SAMPLE_RATE as f64) as usize;
    let sustain_samples = (NOTE_SECONDS * SAMPLE_RATE as f64) as usize;
    let release_samples = (RELEASE_SECONDS * SAMPLE_RATE as f64) as usize;

    // Include attack + sustain + release in the generated file.
    let total_samples = attack_samples + sustain_samples + release_samples;
    let mut phase = 0.0_f64;

    for i in 0..total_samples {
        let envelope = if i < attack_samples {
            let progress = i as f64 / attack_samples.max(1) as f64;
            0.5 - 0.5 * (std::f64::consts::PI * progress).cos()
        } else if i < attack_samples + sustain_samples {
            1.0
        } else {
            let release_i = i - attack_samples - sustain_samples;
            let progress = release_i as f64 / release_samples.max(1) as f64;
            0.5 + 0.5 * (std::f64::consts::PI * progress).cos()
        };

        let sample = (phase.sin() * GAIN * envelope).clamp(-1.0, 1.0);
        let pcm = (sample * i16::MAX as f64) as i16;

        // Duplicate mono sample into left and right channels.
        writer.write_sample(pcm)?;
        writer.write_sample(pcm)?;

        phase = (phase + phase_step) % TAU;
    }

    writer.finalize()?;
    println!("Wrote sine_test.wav");
    Ok(())
}