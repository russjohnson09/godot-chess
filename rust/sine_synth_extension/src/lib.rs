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
                                phase = 0.0;
                                phase_step = TAU * frequency / SAMPLE_RATE;
                                samples_left =
                                    (duration_seconds.max(0.0) * SAMPLE_RATE) as i64;
                            }
                        }
                    }

                    let mut block = Vec::with_capacity(BLOCK_SIZE);

                    for _ in 0..BLOCK_SIZE {
                        let sample = if samples_left > 0 {
                            let value = (phase.sin() * gain) as f32;
                            phase = (phase + phase_step) % TAU;
                            samples_left -= 1;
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
                    thread::sleep(Duration::from_micros(
                        (BLOCK_SIZE as f64 / SAMPLE_RATE * 1_000_000.0) as u64,
                    ));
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