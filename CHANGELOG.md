# Changelog

## v0.4.0 - 2024-02-05
* `histogram`: byte histogram + entropy bits
* FFI: rc_histogram, rc_entropy (caller-allocated
  [256]u32, no allocation on the Rust side)
* no_std build: the entropy fast path (all-zero,
  uniform) does not need libm

## v0.3.0 - 2023-03-20
* SumStream streaming sum, rc_sum_stream_*

## v0.2.0 - 2020-03-10
* FFI surface (rc_*), the C ABI
