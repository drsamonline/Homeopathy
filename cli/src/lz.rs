/// Minimal zero-dependency LZ77 decompressor for embedded clinical datasets.
/// Format:
/// - `0x00, len(1..=255), <len raw bytes>` -> literal run
/// - `0x01, dist_lo, dist_hi, len(4..=255)` -> back-reference (distance 1..=4095)
pub fn decompress(encoded: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(encoded.len() * 3);
    let mut pos = 0usize;
    while pos < encoded.len() {
        let tag = encoded[pos];
        pos += 1;
        match tag {
            0x00 => {
                let len = *encoded.get(pos).ok_or("truncated literal len")? as usize;
                pos += 1;
                let end = pos + len;
                if end > encoded.len() {
                    return Err("truncated literal payload".into());
                }
                out.extend_from_slice(&encoded[pos..end]);
                pos = end;
            }
            0x01 => {
                if pos + 3 > encoded.len() {
                    return Err("truncated match token".into());
                }
                let dist = (encoded[pos] as usize) | ((encoded[pos + 1] as usize) << 8);
                let len = encoded[pos + 2] as usize;
                pos += 3;
                if dist == 0 || dist > out.len() {
                    return Err("invalid match distance".into());
                }
                for _ in 0..len {
                    let b = out[out.len() - dist];
                    out.push(b);
                }
            }
            other => return Err(format!("invalid compression tag {other}")),
        }
    }
    Ok(out)
}
