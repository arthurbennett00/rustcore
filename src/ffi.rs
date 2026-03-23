//! The C ABI (2026-03: crc32 added).
//!
//! New symbol:
//!   rc_crc32(data, len) -> u32
//!
//! No out pointer: the result is a single u32,
//! the return value is the value. The smallest
//! possible ABI surface for a checksum.
pub const RC_OK: i32 = 0;
pub const RC_NULL: i32 = 1;
pub const RC_OVERFLOW: i32 = 2;
pub const RC_INTERNAL: i32 = 3;

use crate::crc;

#[no_mangle]
pub unsafe extern "C" fn rc_crc32(
    data: *const u8,
    len: u64,
) -> u32 {
    if data.is_null() {
        return 0;
    }
    if len > usize::MAX as u64 {
        return 0;
    }
    let slice =
        std::slice::from_raw_parts(data, len as usize);
    crc::crc32(slice)
}
