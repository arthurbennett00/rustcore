//! Hex dump (2025-01).
//!
//! The cloudpipe worker's "what did the plugin
//! actually receive" debugging path used to be
//! `cat | xxd` with xxd installed in the container.
//! A 60-line dump with no dependencies is the same
//! thing; the format is deliberately xxd-compatible
//! so old logs can be diffed against new ones.
pub fn dump(data: &[u8], out: &mut dyn std::fmt::Write) -> std::fmt::Result {
    for (i, chunk) in data.chunks(16).enumerate() {
        let off = i * 16;
        write!(out, "{:08x}  ", off)?;
        // 16 bytes, a space after byte 8 for the
        // classic xxd gap
        for (j, &b) in chunk.iter().enumerate() {
            if j == 8 {
                write!(out, " ")?;
            }
            write!(out, "{:02x} ", b)?;
        }
        // pad to 16 bytes of hex
        for _ in chunk.len()..16 {
            write!(out, "   ")?;
        }
        write!(out, " |")?;
        for &b in chunk {
            let c = if b.is_ascii_graphic() {
                b as char
            } else {
                '.'
            };
            write!(out, "{}", c)?;
        }
        write!(out, "|")?;
        if chunk.len() < 16 || i + 1 < data.chunks(16).count() {
            writeln!(out)?;
        }
    }
    Ok(())
}

fn is_ascii_graphic(b: u8) -> bool {
    (0x20..0x7f).contains(&b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    #[test]
    fn format_shape() {
        let mut s = String::new();
        dump(&[0x48, 0x69, 0x00, 0xff], &mut s).unwrap();
        let first = s.lines().next().unwrap().to_string();
        assert!(first.starts_with("00000000  48 69 00 ff"));
        assert!(first.ends_with("|Hi..|"));
    }
}
