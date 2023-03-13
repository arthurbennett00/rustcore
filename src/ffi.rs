//! The C ABI (2023-03: streaming sum added).
//!
//! New symbols:
//!   rc_sum_stream_new()  -> handle (u64)
//!   rc_sum_stream_update(handle, ptr, len) -> i32
//!   rc_sum_stream_digest(handle) -> u64
//!   rc_sum_stream_drop(handle)
//!
//! Handles are indices into a global registry
//! (the 2019 BUF global was single-buffer; the
//! registry generalizes it). The registry is a
//! BTreeMap, not a Vec: handle reuse after a drop
//! would corrupt a stale caller, and a monotonic
//! counter with a slot table is not worth it at
//! this scale.
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use crate::simd::SumStream;

static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);
static STREAMS: Mutex<BTreeMap<u64, SumStream>> =
    Mutex::new(BTreeMap::new());

pub const RC_OK: i32 = 0;
pub const RC_NULL: i32 = 1;
pub const RC_OVERFLOW: i32 = 2;
pub const RC_INTERNAL: i32 = 3;

#[no_mangle]
pub extern "C" fn rc_sum_stream_new() -> u64 {
    let h = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
    STREAMS
        .lock()
        .unwrap()
        .insert(h, SumStream::new());
    h
}

#[no_mangle]
pub unsafe extern "C" fn rc_sum_stream_update(
    handle: u64,
    data: *const u8,
    len: u64,
) -> i32 {
    if data.is_null() {
        return RC_NULL;
    }
    if len > usize::MAX as u64 {
        return RC_OVERFLOW;
    }
    let mut map = STREAMS.lock().unwrap();
    match map.get_mut(&handle) {
        Some(s) => {
            s.update(std::slice::from_raw_parts(
                data, len as usize));
            RC_OK
        }
        None => RC_NULL,
    }
}

#[no_mangle]
pub extern "C" fn rc_sum_stream_digest(handle: u64) -> u64 {
    STREAMS
        .lock()
        .unwrap()
        .get(&handle)
        .map(|s| s.digest())
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn rc_sum_stream_drop(handle: u64) {
    STREAMS.lock().unwrap().remove(&handle);
}
