#[path = "../synth.rs"]
mod synth;

use rodio::buffer::SamplesBuffer;
use std::num::{NonZeroU16, NonZeroU32};
use std::thread;
use std::time::Duration;
use synth::SineSynthCore;

// cargo run --features audio-test --bin play_a4
fn main() {
    const SAMPLE_RATE: u32 = 44_100;
    const NOTE_SECONDS: f64 = 2.0;

    let mut core = SineSynthCore::new(SAMPLE_RATE as f64);
    core.note_on(69, NOTE_SECONDS); // MIDI 69 = A4

    // Render enough samples for the note, its attack, and release.
    let frames = core.render_block(
        (SAMPLE_RATE as f64 * (NOTE_SECONDS + 0.2)) as usize,
    );

    // Rodio expects interleaved samples: left, right, left, right...
    let samples: Vec<f32> = frames
        .into_iter()
        .flat_map(|(left, right)| [left, right])
        .collect();

    let source = SamplesBuffer::new(
        NonZeroU16::new(2).unwrap(),
        NonZeroU32::new(SAMPLE_RATE).unwrap(),
        samples,
    );

    let output = rodio::DeviceSinkBuilder::open_default_sink()
        .expect("Could not open the default audio output device");

    output.mixer().add(source);

    // Keep the output device alive until playback finishes.
    thread::sleep(Duration::from_secs_f64(NOTE_SECONDS + 0.5));
}