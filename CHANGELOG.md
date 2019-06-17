# Changelog

## v0.1.0 - 2019-06-15
* `Buffer`: owned byte buffer, scalar `sum`
* `simd::sum`: SSE2 baseline, AVX2 fast path,
  runtime dispatch via `__cpuid_count`
* published as rlib only
