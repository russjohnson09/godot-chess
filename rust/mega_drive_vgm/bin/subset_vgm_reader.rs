use std::{env, fs};

fn u32le(b: &[u8], at: usize) -> Result<u32, String> {
    let bytes: [u8; 4] = b
        .get(at..at + 4)
        .ok_or("truncated 32-bit value")?
        .try_into()
        .map_err(|_| "invalid 32-bit value")?;
    Ok(u32::from_le_bytes(bytes))
}

fn byte(b: &[u8], at: usize) -> Result<u8, String> {
    b.get(at).copied().ok_or_else(|| "truncated command".into())
}


// cargo run --bin subset_vgm_reader -- vgz/sonic-title.vgm
fn main() -> Result<(), String> {
    let path = env::args().nth(1).ok_or("usage: vgm-dump FILE.vgm")?;
    let data = fs::read(path).map_err(|e| e.to_string())?;

    if data.get(..4) != Some(b"Vgm ") {
        return Err("not a VGM file".into());
    }

    let version = u32le(&data, 8)?;
    let data_start = if version >= 0x150 {
        let offset = u32le(&data, 0x34)? as usize;
        if offset == 0 { 0x40 } else { 0x34 + offset }
    } else {
        0x40
    };

    if data_start > data.len() {
        return Err("invalid VGM data offset".into());
    }

    let (mut i, mut samples) = (data_start, 0u64);

    while i < data.len() {
        let cmd = byte(&data, i)?;
        i += 1;

        match cmd {
            0x50 => {
                let value = byte(&data, i)?;
                i += 1;
                println!("{samples:>10} samples  SN76489 write {value:#04x}");
            }
            0x52 | 0x53 => {
                let reg = byte(&data, i)?;
                let value = byte(&data, i + 1)?;
                i += 2;
                let port = cmd - 0x52;
                println!(
                    "{samples:>10} samples  YM2612 port {port}, reg {reg:#04x} = {value:#04x}"
                );
            }
            0x61 => {
                let lo = byte(&data, i)?;
                let hi = byte(&data, i + 1)?;
                i += 2;
                samples += u16::from_le_bytes([lo, hi]) as u64;
            }
            0x62 => samples += 735,
            0x63 => samples += 882,
            0x70..=0x7f => samples += (cmd & 0x0f) as u64 + 1,
            0x66 => break,

            // Data block: 0x67 0x66 type size[4] data[size]
            0x67 => {
                if byte(&data, i)? != 0x66 {
                    return Err(format!("invalid data block at {:#x}", i - 1));
                }
                i += 1; // compatibility byte
                let _block_type = byte(&data, i)?;
                i += 1;
                let size = u32le(&data, i)? as usize;
                i += 4;
                i = i.checked_add(size).ok_or("data block size overflow")?;
                if i > data.len() {
                    return Err("truncated data block".into());
                }
            }

            other => {
                return Err(format!("unsupported VGM command {other:#04x} at {:#x}", i - 1));
            }
        }
    }

    Ok(())
}