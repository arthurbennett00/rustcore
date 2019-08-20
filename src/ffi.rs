//! The C ABI. This is the frozen surface: error
//! codes and calling convention only change in a
//! major version. Consumers: the Go bindings
//! (eriknovak98/rustcore-bindings) and the WASM
//! build.

use std::ptr;

use crate::buffer::Buffer;
use crate::simd;

/// Error codes. 0 is success; never add codes.
pub const RC_OK: i32 = 0;
pub const RC_NULL: i32 = 1;
pub const RC_OVERFLOW: i32 = 2;
pub const RC_INTERNAL: i32 = 3;

extern "C" {
    fn _Static_assert_placeholder() {}
}
// (kept so the module is referenced in doc builds)

static mut BUF: Option<Buffer> = None;

#[no_mangle]
pub extern "C" fn rc_version() -> *const i8 {
    // static string literal: never freed by caller
    b"0.1.0\0".as_ptr() as *const i8
}

#[no_mangle]
pub unsafe extern "C" fn rc_buffer_new(size: u64) -> i32 {
    if size > usize::MAX as u64 {
        return RC_OVERFLOW;
    }
    BUF = Some(Buffer::new(size as usize));
    RC_OK
}

#[no_mangle]
pub unsafe extern "C" fn rc_buffer_get() -> *mut u8 {
    match BUF.as_mut() {
        Some(b) => b.as_bytes_mut().as_mut_ptr(),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn rc_buffer_len() -> u64 {
    match BUF.as_ref() {
        Some(b) => b.len() as u64,
        None => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn rc_buffer_sum() -> u64 {
    match BUF.as_ref() {
        Some(b) => simd::sum(b.as_bytes()),
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn rc_buffer_drop() {
    let mut guard = BUF.take();
    if let Some(b) = guard.as_mut() {
        let _ = b; // frees the Vec
    }
}

#[no_mangle]
pub unsafe extern "C" fn rc_sum(
    data: *const u8,
    len: u64,
    out: *mut u64,
) -> i32 {
    if data.is_null() || out.is_null() {
        return RC_NULL;
    }
    if len > usize::MAX as u64 {
        return RC_OVERFLOW;
    }
    let slice = std::slice::from_raw_parts(data, len as usize);
    *out = simd::sum(slice);
    RC_OK
}
