# Benchmarks

Generated from `benchmarks.json` by `just bench <day>` / `just bench-all` / `just benchmarks [mode]`. In-process columns time `process()` only; Wall is hyperfine's whole-process time when hyperfine was installed. Rank and ×fastest compare medians within one day and part. Numbers from different machines are not comparable; see Runs.

## Results

| Day | Part | Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|---:|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 01 | 1 | 1 | `day-01-rust-v2` | 1.86 µs | 1.00× | 1.84 µs | 1.88 µs ± 542 ns | 2.31 µs | 99900 | -28.0 KiB | 519 µs ± 32.2 µs |
| 01 | 1 | 2 | `day-01-rust-v1` | 6.25 µs | 3.36× | 5.85 µs | 6.30 µs ± 630 ns | 7.26 µs | 99900 | 20.0 KiB | 538 µs ± 37.4 µs |
| 01 | 1 | 3 | `day-01-go-v1` | 12.0 µs | 6.42× | 10.5 µs | 12.9 µs ± 5.96 µs | 42.5 µs | 76836 | 6.32 MiB | 990 µs ± 97.1 µs |
| 01 | 2 | 1 | `day-01-rust-v1` | 6.23 µs | 1.00× | 6.18 µs | 6.29 µs ± 1.69 µs | 7.75 µs | 99900 | -4.00 KiB | 522 µs ± 34.6 µs |
| 01 | 2 | 2 | `day-01-rust-v2` | 6.43 µs | 1.03× | 6.28 µs | 6.49 µs ± 421 ns | 7.97 µs | 99900 | 44.0 KiB | 524 µs ± 36.0 µs |
| 01 | 2 | 3 | `day-01-go-v1` | 6.74 µs | 1.08× | 6.35 µs | 7.43 µs ± 5.05 µs | 15.1 µs | 99900 | 6.23 MiB | 979 µs ± 93.5 µs |

## Runs

- `day-01-go-v1`: benchmarked 2026-11-04 on AMD Ryzen 9 3900X 12-Core Processor, Linux 7.3.0-4-cachyos (x86_64), commit c824b59
- `day-01-rust-v1`: benchmarked 2026-11-04 on AMD Ryzen 9 3900X 12-Core Processor, Linux 7.3.0-4-cachyos (x86_64), commit c824b59
- `day-01-rust-v2`: benchmarked 2026-11-04 on AMD Ryzen 9 3900X 12-Core Processor, Linux 7.3.0-4-cachyos (x86_64), commit c824b59
