//! The C ABI (2025-02: dump added).
//!
//! New symbol:
//!   rc_dump(data, len, out, out_cap) -> i32
//!
//! out is a caller buffer; the return is the
//! number of bytes written (excluding the NUL).
//! RC_OVERFLOW if the dump does not fit; the
//! caller sizes out at len * 4 + 64 (a generous
//! bound: 16 hex + 16 ascii + 16 offset per line).
use std::ptr;

use crate::dump;

pub const RC_OK: i32 = 0;
pub const RC_NULL: i32 = 1;
pub const RC_OVERFLOW: i32 = 2;
pub const RC_INTERNAL: i32 = 3;

/// Writer over a raw pointer + capacity.
struct RawWriter {
    ptr: *mut u8,
    cap: usize,
    pos: usize,
}

impl std::fmt::Write for RawWriter {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let b = s.as_bytes();
        if self.pos + b.len() > self.cap {
            return Err(std::fmt::Error);
        }
        unsafe {
            ptr::copy_nonoverlapping(
                b.as_ptr(), self.ptr.add(self.pos), b.len());
        }
        self.pos += b.len();
        Ok(())
    }
}

#[no_mangle]
pub unsafe extern "C" fn rc_dump(
    data: *const u8,
    len: u64,
    out: *mut u8,
    out_cap: u64,
) -> i32 {
    if data.is_null() || out.is_null() {
        return RC_NULL;
    }
    if len > usize::MAX as u64 || out_cap > usize::MAX as u64 {
        return RC_OVERFLOW;
    }
    let slice =
        std::slice::from_raw_parts(data, len as usize);
    let mut w = RawWriter {
        ptr: out,
        cap: out_cap as usize,
        pos: 0,
    };
    if dump::dump(slice, &mut w).is_err() {
        return RC_OVERFLOW;
    }
    // NUL-terminate so C callers can print it
    if w.pos < w.cap {
        *out.add(w.pos) = 0;
    }
    w.pos as i32
}
