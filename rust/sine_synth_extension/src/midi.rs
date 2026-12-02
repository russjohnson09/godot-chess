#[derive(Debug, Clone, PartialEq)]
pub struct TimedNote {
    pub midi_note: u8,
    pub start_seconds: f64,
    pub duration_seconds: f64,
}

/// Parse tokens such as "C4:1 G4:2".
/// The number after ':' is the note length in beats.
pub fn parse_sequence(text: &str, bpm: f64) -> Result<Vec<TimedNote>, String> {
    if bpm <= 0.0 {
        return Err("BPM must be greater than zero".into());
    }

    let seconds_per_beat = 60.0 / bpm;
    let mut notes = Vec::new();
    let mut start_seconds = 0.0;

    for token in text.split_whitespace() {
        let (pitch, beats_text) = token
            .split_once(':')
            .ok_or_else(|| format!("Expected NOTE:BEATS, got '{token}'"))?;

        let beats: f64 = beats_text
            .parse()
            .map_err(|_| format!("Invalid beat length in '{token}'"))?;

        if beats <= 0.0 {
            return Err(format!("Beat length must be positive in '{token}'"));
        }

        let midi_note = parse_pitch(pitch)
            .ok_or_else(|| format!("Invalid note name '{pitch}'"))?;

        let duration_seconds = beats * seconds_per_beat;

        notes.push(TimedNote {
            midi_note,
            start_seconds,
            duration_seconds,
        });

        start_seconds += duration_seconds;
    }

    Ok(notes)
}

fn parse_pitch(pitch: &str) -> Option<u8> {
    let bytes = pitch.as_bytes();
    if bytes.len() < 2 {
        return None;
    }

    let semitone = match bytes[0].to_ascii_uppercase() {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return None,
    };

    let octave: i32 = pitch[1..].parse().ok()?;
    let midi_note = (octave + 1) * 12 + semitone;

    u8::try_from(midi_note).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_twinkle_twinkle() {
        // Twinkle Twinkle Little Star, first phrase, in C major.
        let sequence = "C4:1 C4:1 G4:1 G4:1 A4:1 A4:1 G4:2";
        let notes = parse_sequence(sequence, 120.0).unwrap();

        assert_eq!(notes.len(), 7);
        assert_eq!(notes[0].midi_note, 60); // C4
        assert_eq!(notes[2].midi_note, 67); // G4
        assert_eq!(notes[4].midi_note, 69); // A4
        assert_eq!(notes[0].start_seconds, 0.0);
        assert_eq!(notes[1].start_seconds, 0.5);
        assert_eq!(notes[6].duration_seconds, 1.0);
    }
}