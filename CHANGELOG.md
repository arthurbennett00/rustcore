# Changelog

## v0.3.0 - 2023-03-20
* `simd::SumStream`: streaming sum (update/digest)
* FFI: rc_sum_stream_new/update/digest/drop
  (handle-based, monotonic handles, no reuse)
* sum() unchanged

## v0.2.0 - 2020-03-10
* FFI surface (rc_*), the C ABI

## v0.1.0 - 2019-06-15
* Buffer, SIMD sum (SSE2/AVX2 dispatch)
