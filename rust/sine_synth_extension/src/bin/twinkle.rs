#[path = "../abc2midi.rs"]
mod abc2midi;

// cargo run --bin twinkle
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mml = "o4 c c g g a a g2";
    let midi_bytes = abc2midi::compile_mml_to_midi(mml)?;
    std::fs::write("twinkle.mid", midi_bytes)?;
    println!("Wrote twinkle.mid");

    Ok(())
}