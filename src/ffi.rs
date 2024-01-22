//! The C ABI (2024-01: histogram added).
//!
//! New symbols:
//!   rc_histogram(data, len, out /* [256]u32 */) -> i32
//!   rc_entropy(out /* [256]u32 */) -> f64
//!
//! The histogram output is a caller-allocated
//! [256]u32 (1 KiB). A fixed size in the calling
//! convention keeps the ABI trivial: no length,
//! no allocation, no free.
use std::ptr;

use crate::histogram;

pub const RC_OK: i32 = 0;
pub const RC_NULL: i32 = 1;
pub const RC_OVERFLOW: i32 = 2;
pub const RC_INTERNAL: i32 = 3;

#[no_mangle]
pub unsafe extern "C" fn rc_histogram(
    data: *const u8,
    len: u64,
    out: *mut u32,
) -> i32 {
    if data.is_null() || out.is_null() {
        return RC_NULL;
    }
    if len > usize::MAX as u64 {
        return RC_OVERFLOW;
    }
    let slice = std::slice::from_raw_parts(data, len as usize);
    let h = histogram::histogram(slice);
    ptr::copy_nonoverlapping(
        h.as_ptr(), out, 256);
    RC_OK
}

#[no_mangle]
pub unsafe extern "C" fn rc_entropy(h: *const u32) -> f64 {
    if h.is_null() {
        return 0.0;
    }
    let arr: [u32; 256] =
        std::ptr::read_unaligned(h as *const [u32; 256]);
    histogram::entropy_bits(&arr)
}
