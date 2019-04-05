//! Owned byte buffer. FFI-safe: the C side only ever
//! passes pointers into memory we allocated here.

pub struct Buffer {
    data: Vec<u8>,
}

impl Buffer {
    /// Zero-filled buffer of `size` bytes.
    pub fn new(size: usize) -> Self {
        Buffer { data: vec![0u8; size] }
    }

    pub fn from_slice(slice: &[u8]) -> Self {
        Buffer { data: slice.to_vec() }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Sum of the bytes, scalar path. The SIMD version
    //! lives in `simd::sum` (added 2019-04-20).
    pub fn sum(&self) -> u64 {
        self.data.iter().fold(0u64, |acc, b| acc + u64::from(*b))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.data
    }

    pub fn as_bytes_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }
}

impl Default for Buffer {
    fn default() -> Self {
        Buffer::new(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_bytes() {
        let b = Buffer::from_slice(&[1, 2, 3, 4]);
        assert_eq!(b.sum(), 10);
        assert_eq!(Buffer::new(0).sum(), 0);
    }
}
