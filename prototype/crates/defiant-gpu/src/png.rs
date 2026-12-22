#![cfg(not(target_arch = "wasm32"))]
//! A small PNG writer for captured frames: 8-bit RGBA, no filtering, and
//! deflate "stored" blocks (no compression), so no image crate is needed.

use std::io;

use defiant_math::num::usize_from_u32;

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
/// Largest stored deflate block.
const STORED_BLOCK_MAX: usize = 65_535;

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1_u32, 0_u32);
    for &byte in bytes {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

fn chunk(out: &mut Vec<u8>, kind: [u8; 4], data: &[u8]) -> io::Result<()> {
    let len = u32::try_from(data.len())
        .map_err(|too_large| io::Error::other(format!("PNG chunk too large: {too_large}")))?;
    out.extend_from_slice(&len.to_be_bytes());
    let mut body = Vec::with_capacity(4 + data.len());
    body.extend_from_slice(&kind);
    body.extend_from_slice(data);
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
    Ok(())
}

fn zlib_stored(data: &[u8]) -> Vec<u8> {
    // zlib header: deflate, 32K window, no preset dictionary, check bits.
    let mut out = vec![0x78, 0x01];
    let mut chunks = data.chunks(STORED_BLOCK_MAX).peekable();
    if data.is_empty() {
        out.extend_from_slice(&[1, 0, 0, 0xFF, 0xFF]);
    }
    while let Some(block) = chunks.next() {
        let last = u8::from(chunks.peek().is_none());
        out.push(last);
        let len = u16::try_from(block.len()).unwrap_or(u16::MAX);
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(block);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

/// Encode tightly packed RGBA pixels as a PNG.
pub(crate) fn encode(width: u32, height: u32, rgba: &[u8]) -> io::Result<Vec<u8>> {
    let row = usize_from_u32(width) * 4;
    let expected = row * usize_from_u32(height);
    if width == 0 || height == 0 || rgba.len() != expected {
        return Err(io::Error::other(
            "pixel count does not match the frame size",
        ));
    }
    let mut raw = Vec::with_capacity(expected + usize_from_u32(height));
    for line in rgba.chunks(row) {
        raw.push(0); // filter: none
        raw.extend_from_slice(line);
    }
    let mut out = SIGNATURE.to_vec();
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit, RGBA, deflate, no filter, no interlace
    chunk(&mut out, *b"IHDR", &ihdr)?;
    chunk(&mut out, *b"IDAT", &zlib_stored(&raw))?;
    chunk(&mut out, *b"IEND", &[])?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{adler32, crc32, encode};

    #[test]
    fn crc32_matches_the_known_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn adler32_matches_the_known_check_value() {
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn a_png_starts_with_the_signature_and_ihdr() {
        let png = encode(2, 2, &[0; 16]).expect("encodes");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_eq!(png.get(12..16), Some(&b"IHDR"[..]));
        assert!(png.ends_with(&[0xAE, 0x42, 0x60, 0x82]));
    }

    #[test]
    fn a_pixel_count_that_does_not_match_is_refused() {
        encode(2, 2, &[0; 15]).unwrap_err();
        encode(0, 2, &[]).unwrap_err();
    }
}
