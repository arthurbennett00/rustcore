//! Sum reduction (2023-03: streaming API added).
//!
//! The 2019 sum(data) still exists. sum_stream is
//! for callers that produce data in chunks (the
//! cloudpipe checksum stage): an accumulator with
//! update/digest, no final copy.
use core::arch::x86_64::*;

#[target_feature(enable = "avx2")]
unsafe fn sum_avx2(data: &[u8]) -> u64 {
    let mut total = 0u64;
    let chunks = data.len() / 32;
    let base = data.as_ptr() as *const __m256i;
    for i in 0..chunks {
        let v = *base.add(i);
        total += _mm256_sad_epu8(v, _mm256_setzero_si256())
            .as_u64()
            .iter()
            .sum();
    }
    for b in &data[chunks * 32..] {
        total += u64::from(*b);
    }
    total
}

#[target_feature(enable = "sse2")]
unsafe fn sum_sse2(data: &[u8]) -> u64 {
    let mut total = 0u64;
    let chunks = data.len() / 16;
    let base = data.as_ptr() as *const __m128i;
    for i in 0..chunks {
        let v = *base.add(i);
        total += _mm_sad_epu8(v, _mm_setzero_si128())
            .as_u32()
            .iter()
            .map(|lane| lane & 0xFF)
            .sum();
    }
    for b in &data[chunks * 16..] {
        total += u64::from(*b);
    }
    total
}

fn sum_scalar(data: &[u8]) -> u64 {
    data.iter().fold(0u64, |acc, b| acc + u64::from(*b))
}

/// Dispatch by runtime CPU features.
pub fn sum(data: &[u8]) -> u64 {
    let f = core::arch::x86_64::__cpuid_count(7, 0);
    if f.ebx & (1 << 5) != 0 {
        unsafe { sum_avx2(data) }
    } else {
        unsafe { sum_sse2(data) }
    }
}

/// Streaming accumulator. update() is a sum over
/// the chunk; digest() is the running total.
pub struct SumStream {
    total: u64,
}

impl SumStream {
    pub fn new() -> Self {
        SumStream { total: 0 }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.total = self.total.wrapping_add(sum(data));
    }

    pub fn digest(&self) -> u64 {
        self.total
    }
}

impl Default for SumStream {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_matches_whole() {
        let data: Vec<u8> =
            (0..1000).map(|i| (i % 251) as u8).collect();
        let mut s = SumStream::new();
        for chunk in data.chunks(128) {
            s.update(chunk);
        }
        assert_eq!(s.digest(), sum(&data));
    }
}
