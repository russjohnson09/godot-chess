mod synth;

use synth::SineSynthCore;

use crossbeam_channel::{bounded, Receiver, Sender};
use godot::classes::RefCounted;
use godot::prelude::*;
use std::f64::consts::TAU;
use std::thread;
use std::time::Duration;

struct SineSynthExtension;

#[gdextension]
unsafe impl ExtensionLibrary for SineSynthExtension {}

enum Command {
    NoteOn { midi_note: i32, duration_seconds: f64 },
}

#[derive(GodotClass)]
#[class(base=RefCounted)]
struct SineSynth {
    base: Base<RefCounted>,
    command_tx: Sender<Command>,
    audio_rx: Receiver<Vec<(f32, f32)>>,
}

#[godot_api]
impl IRefCounted for SineSynth {
    fn init(base: Base<RefCounted>) -> Self {
        const SAMPLE_RATE: f64 = 44100.0;
        const BLOCK_SIZE: usize = 256;

        let (command_tx, command_rx) = bounded::<Command>(16);
        let (audio_tx, audio_rx) = bounded::<Vec<(f32, f32)>>(8);

        thread::Builder::new()
            .name("sine-synth".into())
            .spawn(move || {
                let mut phase = 0.0_f64;
                let mut phase_step = 0.0_f64;
                let mut samples_left = 0_i64;
                let gain = 0.2_f64;

                let attack_samples = (0.015 * SAMPLE_RATE) as i64; // 15 ms
                let release_samples = (0.150 * SAMPLE_RATE) as i64; // 150 ms

                let mut attack_left = 0_i64;
                let mut sustain_left = 0_i64;
                let mut release_left = 0_i64;
                let mut release_start_level = 0.0_f64;
                let mut release_started = false;

                loop {
                    // Apply any pending note commands.
                    while let Ok(command) = command_rx.try_recv() {
                        match command {
                            Command::NoteOn {
                                midi_note,
                                duration_seconds,
                            } => {
                                let frequency =
                                    440.0 * 2.0_f64.powf((midi_note as f64 - 69.0) / 12.0);
                                phase_step = TAU * frequency / SAMPLE_RATE;
                                samples_left =
                                    (duration_seconds.max(0.0) * SAMPLE_RATE) as i64;
                                
                                attack_left = attack_samples.max(1);
                                sustain_left = (duration_seconds.max(0.0) * SAMPLE_RATE) as i64;
                                release_left = 0;
                                release_start_level = 0.0;
                                release_started = false;
                            }
                        }
                    }

                    let mut block = Vec::with_capacity(BLOCK_SIZE);

                    for _ in 0..BLOCK_SIZE {
                        let envelope = if attack_left > 0 {
                            let progress = 1.0 - attack_left as f64 / attack_samples.max(1) as f64;
                            attack_left -= 1;
                            0.5 - 0.5 * (std::f64::consts::PI * progress).cos()
                        } else if sustain_left > 0 {
                            sustain_left -= 1;
                            1.0
                        } else if !release_started {
                            release_started = true;
                            release_start_level = 1.0;
                            release_left = release_samples.max(1);
                            1.0
                        } else if release_left > 0 {
                            let progress = 1.0 - release_left as f64 / release_samples.max(1) as f64;
                            release_left -= 1;
                            release_start_level
                                * (0.5 + 0.5 * (std::f64::consts::PI * progress).cos())
                        } else {
                            0.0
                        };

                        let sample = if envelope > 0.0 {
                            let value = (phase.sin() * gain * envelope) as f32;
                            phase = (phase + phase_step) % TAU;
                            value
                        } else {
                            0.0
                        };

                        block.push((sample, sample));
                    }

                    // Wait briefly if Godot hasn't consumed earlier blocks.
                    if audio_tx.send(block).is_err() {
                        break; // The Godot object was freed.
                    }

                    // Approximate the time needed to generate one block.
                    // thread::sleep(Duration::from_micros(
                    //     (BLOCK_SIZE as f64 / SAMPLE_RATE * 1_000_000.0) as u64,
                    // ));

                }
            })
            .expect("failed to start sine synth thread");

        Self {
            base,
            command_tx,
            audio_rx,
        }
    }
}

#[godot_api]
impl SineSynth {
    #[func]
    fn note_on(&self, midi_note: i32, duration_seconds: f64) {
        let _ = self.command_tx.send(Command::NoteOn {
            midi_note,
            duration_seconds,
        });
    }

    /// Get one generated block, or an empty array if none is ready.
    #[func]
    fn try_get_block(&self) -> PackedVector2Array {
        let mut frames = PackedVector2Array::new();

        if let Ok(block) = self.audio_rx.try_recv() {
            for (left, right) in block {
                frames.push(Vector2::new(left, right));
            }
        }

        frames
    }
}