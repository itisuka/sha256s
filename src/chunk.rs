//! Chunk sizing helpers shared by the CLI and the tests.

use std::io::{self, Read};

use crate::sha256::Sha256;

/// Read size used when `--chunk` is not given.
pub const DEFAULT_CHUNK: usize = 65_536;
/// Smallest accepted read size.
pub const MIN_CHUNK: usize = 1;
/// Largest accepted read size, 8 MiB.
pub const MAX_CHUNK: usize = 8 * 1024 * 1024;

/// Parse a `--chunk` value, rejecting zero, text, and oversize input.
pub fn parse_chunk(raw: &str) -> Result<usize, String> {
    let value: usize = raw
        .trim()
        .parse()
        .map_err(|_| format!("chunk is not a byte count: {raw}"))?;
    if value < MIN_CHUNK {
        return Err(format!("chunk must be at least {MIN_CHUNK}"));
    }
    if value > MAX_CHUNK {
        return Err(format!("chunk must be at most {MAX_CHUNK}"));
    }
    Ok(value)
}

/// Pull the reader through in `size`-byte reads and report the byte total.
pub fn for_each_chunk<R: Read>(
    mut reader: R,
    size: usize,
    mut sink: impl FnMut(&[u8]),
) -> io::Result<u64> {
    let size = size.clamp(MIN_CHUNK, MAX_CHUNK);
    let mut buf = vec![0u8; size];
    let mut total = 0u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        sink(&buf[..n]);
    }
    Ok(total)
}

/// Hash everything the reader yields, one chunk at a time.
pub fn hash_reader<R: Read>(mut reader: R, chunk: usize) -> io::Result<String> {
    let mut hasher = Sha256::new();
    for_each_chunk(&mut reader, chunk, |part| hasher.update(part))?;
    Ok(hasher.hex_digest())
}
