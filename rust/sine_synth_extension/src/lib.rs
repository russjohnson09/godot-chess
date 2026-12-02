mod synth;

use crossbeam_channel::{bounded, Receiver, Sender};
use godot::classes::RefCounted;
use godot::prelude::*;
use std::thread;
use synth::SineSynthCore;

struct SineSynthExtension;

#[gdextension]
unsafe impl ExtensionLibrary for SineSynthExtension {}

enum Command {
    NoteOn {
        midi_note: i32,
        duration_seconds: f64,
    },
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
        const SAMPLE_RATE: f64 = 44_100.0;
        const BLOCK_SIZE: usize = 256;

        let (command_tx, command_rx) = bounded::<Command>(16);
        let (audio_tx, audio_rx) = bounded::<Vec<(f32, f32)>>(8);

        thread::Builder::new()
            .name("sine-synth".into())
            .spawn(move || {
                let mut core = SineSynthCore::new(SAMPLE_RATE);

                loop {
                    while let Ok(command) = command_rx.try_recv() {
                        match command {
                            Command::NoteOn {
                                midi_note,
                                duration_seconds,
                            } => core.note_on(midi_note, duration_seconds),
                        }
                    }

                    let block = core.render_block(BLOCK_SIZE);

                    if audio_tx.send(block).is_err() {
                        break; // The Godot object was freed.
                    }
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

    /// Return one generated block, or an empty array if none is ready.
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