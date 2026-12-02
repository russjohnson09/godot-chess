cargo install --git https://github.com/h1romas4/chipstream --bin csplay --locked cstools
csplay song.vgm song.wav


# Test
```
cargo test
```

# Build
```
cargo check
cargo build
```




https://www.zophar.net/utilities/vgm.html

https://github.com/vgmrips/vgmplay-legacy

https://vgmrips.net/forum/index.php


https://vgmrips.net/packs/pack/sonic-the-hedgehog-sega-mega-drive


https://github.com/T0biasCZe/VGM_Player_SN76489_Sonic_The_Hedgehog/blob/master/README.md



gzip -dc track.vgz > track.vgm


https://ocremix.org/info/VGM_Format_Specification

A VGM stream is a sequence of commands after its header. For a Mega Drive file, the main writes are 0x50 dd (SN76489), 0x52 aa dd (YM2612 port 0), and 0x53 aa dd (YM2612 port 1); wait commands tell you when those writes occur. The data start is at 0x40 for older files, or at 0x34 + the little-endian offset stored at 0x34 for VGM 1.50 and newer. 
ocremix.org

Here’s a small Rust starting point that prints those writes and accumulates elapsed VGM samples. It handles common waits and skips VGM data blocks; it deliberately errors on other command types, so it’s a subset parser rather than a complete VGM implementation.


https://github.com/h1romas4/rust-synth-emulation


YM2612 and SN76489 output with deliberate gain/headroom, then clamp or otherwise manage peaks.


https://duck.ai/?chatID=d1ca135a-4a13-4db1-ad38-e59015825cdc


cargo install --git https://github.com/h1romas4/chipstream --bin csplay --locked cstools
csplay song.vgm song.wav


https://github.com/RustAudio/cpal/blob/master/src/host/wasapi/device.rs