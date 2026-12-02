/// Compile Sakura MML source into Standard MIDI File bytes.
pub fn compile_mml_to_midi(source: &str) -> Result<Vec<u8>, String> {
    let midi = sakuramml::compile_to_midi(source, sakuramml::SAKURA_DEBUG_NONE);

    // A Standard MIDI File begins with the ASCII chunk identifier "MThd".
    if midi.starts_with(b"MThd") {
        Ok(midi)
    } else {
        Err("Sakura MML compiler did not return a valid MIDI file".to_string())
    }
}