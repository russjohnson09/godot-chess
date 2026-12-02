#[path = "../synth.rs"]
mod synth;

use midly::{MidiMessage, Smf, Timing, TrackEventKind};
use rodio::buffer::SamplesBuffer;
use std::collections::HashMap;
use std::fs;
use std::num::{NonZeroU16, NonZeroU32};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;
use synth::SineSynthCore;

const SAMPLE_RATE: u32 = 44_100;
const TEMPO_MICROSECONDS_PER_BEAT: f64 = 500_000.0; // 120 BPM
const ATTACK_SECONDS: f64 = 0.015;
const RELEASE_SECONDS: f64 = 0.150;


// https://miditoolbox.com/player
// cargo run --features audio-test --bin play_midi -- twinkle.mid
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("Usage: cargo run --features audio-test --bin play_midi -- path/to/file.mid")?;

    let midi_bytes = fs::read(&path)?;
    let smf = Smf::parse(&midi_bytes)?;

    let ticks_per_beat = match smf.header.timing {
        Timing::Metrical(ticks) => ticks.as_int() as f64,
        Timing::Timecode(_, _) => {
            return Err("This example supports metrical MIDI timing, not timecode timing".into());
        }
    };

    let notes = extract_notes(&smf, ticks_per_beat)?;
    if notes.is_empty() {
        return Err("No paired note-on/note-off events found in the MIDI file".into());
    }

    let mut core = SineSynthCore::new(SAMPLE_RATE as f64);
    let mut samples = Vec::<f32>::new();
    let mut cursor_seconds = 0.0;
    let mut previous_midi_end = 0.0;

    for (i, &(midi_note, start_seconds, duration_seconds)) in notes.iter().enumerate() {
        // Reject only overlapping MIDI note durations, not overlapping release tails.
        if start_seconds < previous_midi_end {
            return Err(format!(
                "Overlapping MIDI notes are unsupported by this monophonic synth (note {midi_note})"
            ).into());
        }

        let silence_frames =
            ((start_seconds - cursor_seconds).max(0.0) * SAMPLE_RATE as f64).round() as usize;
        append_stereo(&mut samples, core.render_block(silence_frames));

        core.note_on(midi_note as i32, duration_seconds);

        let natural_note_frames = ((duration_seconds
            + ATTACK_SECONDS
            + RELEASE_SECONDS
            + 0.01)
            * SAMPLE_RATE as f64)
            .ceil() as usize;

        // If another note starts before this one's release finishes, truncate the
        // release at the next onset rather than shifting the next note late.
        let frames_until_next_note = notes.get(i + 1).map(|next| {
            ((next.1 - start_seconds).max(0.0) * SAMPLE_RATE as f64).round() as usize
        });

        let frames_to_render = frames_until_next_note
            .map(|next_frames| natural_note_frames.min(next_frames))
            .unwrap_or(natural_note_frames);

        append_stereo(&mut samples, core.render_block(frames_to_render));

        cursor_seconds = start_seconds + frames_to_render as f64 / SAMPLE_RATE as f64;
        previous_midi_end = start_seconds + duration_seconds;
    }

    let source = SamplesBuffer::new(
        NonZeroU16::new(2).unwrap(),
        NonZeroU32::new(SAMPLE_RATE).unwrap(),
        samples,
    );

    let output = rodio::DeviceSinkBuilder::open_default_sink()
        .map_err(|err| format!("Could not open default audio output: {err}"))?;
    output.mixer().add(source);

    thread::sleep(Duration::from_secs_f64(cursor_seconds + 0.5));
    Ok(())
}

fn append_stereo(destination: &mut Vec<f32>, frames: Vec<(f32, f32)>) {
    for (left, right) in frames {
        destination.push(left);
        destination.push(right);
    }
}

fn finish_note(
    pitch: u8,
    end_tick: u64,
    ticks_per_beat: f64,
    note_starts: &mut HashMap<u8, Vec<u64>>,
    notes: &mut Vec<(u8, f64, f64)>,
) {
    if let Some(starts) = note_starts.get_mut(&pitch) {
        if let Some(start_tick) = starts.pop() {
            let start_seconds = ticks_to_seconds(start_tick, ticks_per_beat);
            let end_seconds = ticks_to_seconds(end_tick, ticks_per_beat);

            notes.push((
                pitch,
                start_seconds,
                (end_seconds - start_seconds).max(0.0),
            ));
        }
    }
}

fn extract_notes(
    smf: &Smf<'_>,
    ticks_per_beat: f64,
) -> Result<Vec<(u8, f64, f64)>, Box<dyn std::error::Error>> {
    let mut note_starts: HashMap<u8, Vec<u64>> = HashMap::new();
    let mut notes = Vec::new();

    for track in &smf.tracks {
        let mut absolute_tick = 0_u64;

        for event in track {
            absolute_tick += event.delta.as_int() as u64;

            if let TrackEventKind::Midi { message, .. } = event.kind {
                match message {
                    MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                        note_starts
                            .entry(key.as_int())
                            .or_default()
                            .push(absolute_tick);
                    }

                    MidiMessage::NoteOff { key, .. } => {
                        finish_note(
                            key.as_int(),
                            absolute_tick,
                            ticks_per_beat,
                            &mut note_starts,
                            &mut notes,
                        );
                    }

                    MidiMessage::NoteOn { key, vel } if vel.as_int() == 0 => {
                        finish_note(
                            key.as_int(),
                            absolute_tick,
                            ticks_per_beat,
                            &mut note_starts,
                            &mut notes,
                        );
                    }

                    _ => {}
                }
            }
        }
    }

    notes.sort_by(|a, b| a.1.total_cmp(&b.1));
    Ok(notes)
}

fn ticks_to_seconds(ticks: u64, ticks_per_beat: f64) -> f64 {
    ticks as f64 * TEMPO_MICROSECONDS_PER_BEAT
        / (ticks_per_beat * 1_000_000.0)
}