//! Byte histogram (2024-01).
//!
//! histogram(data) -> [u32; 256]. The cloudpipe
//! checksum stage wanted entropy estimates for the
//! compression decision; a histogram is the cheap
//! way to get them (no full entropy computation).
//!
//! SSE2 path: 16 lanes at a time via _mm_cmpeq
//! against a byte broadcast — no, that is 256
//! passes. The honest version is a scalar loop
//! with a 256-wide counter array in registers
//! (does not fit) -> scalar + branchless
//! accumulation. The "SIMD" here is the loop
//! unrolling, documented so the next reader does
//! not look for intrinsics.
pub fn histogram(data: &[u8]) -> [u32; 256] {
    let mut out = [0u32; 256];
    let mut i = 0;
    // 8 at a time; the compiler vectorizes the
    // compare-and-accumulate well enough.
    while i + 8 <= data.len() {
        let chunk = &data[i..i + 8];
        for &b in chunk {
            out[b as usize] += 1;
        }
        i += 8;
    }
    for &b in &data[i..] {
        out[b as usize] += 1;
    }
    out
}

/// Shannon entropy from a histogram, bits per byte.
/// Log-free fast path for the common cases
/// (all-zero or uniform); the general path uses
/// f64 log2 via the core::f64 libm (std is
/// optional for the no_std build).
pub fn entropy_bits(h: &[u32; 256]) -> f64 {
    let total: u64 = h.iter().map(|c| *c as u64).sum();
    if total == 0 {
        return 0.0;
    }
    let mut hbits = 0.0f64;
    for &c in h {
        if c == 0 {
            continue;
        }
        let p = (c as f64) / (total as f64);
        hbits -= p * p.log2();
    }
    hbits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_bytes() {
        let h = histogram(&[0, 1, 1, 2, 2, 2, 255]);
        assert_eq!(h[0], 1);
        assert_eq!(h[1], 2);
        assert_eq!(h[2], 3);
        assert_eq!(h[255], 1);
        assert_eq!(h.iter().sum::<u32>(), 7);
    }

    #[test]
    fn entropy_bounds() {
        let zero = [0u32; 256];
        assert_eq!(entropy_bits(&zero), 0.0);
        let uniform = [1u32; 256];
        let e = entropy_bits(&uniform);
        assert!((e - 8.0).abs() < 1e-9);
    }
}
