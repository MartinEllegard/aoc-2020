# Benchmarks

Generated from `benchmarks.json` by `just bench <day>` / `just bench-all` / `just benchmarks [mode]`. In-process columns time `process()` only; Wall is hyperfine's whole-process time when hyperfine was installed. Rank and ×fastest compare medians within one day and part. Numbers from different machines are not comparable; see Runs.

## Results

| Day | Part | Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|---:|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 01 | 1 | 1 | `day-01-rust-v1` | 6.89 µs | 1.00× | 6.46 µs | 6.95 µs ± 431 ns | 8.58 µs | 99900 | 0 B | 533 µs ± 31.6 µs |
| 01 | 1 | 2 | `day-01-go-v1` | 11.9 µs | 1.73× | 10.4 µs | 13.0 µs ± 5.78 µs | 41.7 µs | 76491 | 6.10 MiB | 987 µs ± 93.0 µs |
| 01 | 2 | 1 | `day-01-rust-v1` | 6.23 µs | 1.00× | 6.18 µs | 6.27 µs ± 359 ns | 7.58 µs | 99900 | 56.0 KiB | 521 µs ± 36.7 µs |
| 01 | 2 | 2 | `day-01-go-v1` | 6.66 µs | 1.07× | 6.34 µs | 7.23 µs ± 4.79 µs | 14.6 µs | 99900 | 6.20 MiB | 984 µs ± 94.4 µs |

## Runs

- `day-01-go-v1`: benchmarked 2026-11-04 on AMD Ryzen 9 3900X 12-Core Processor, Linux 7.3.0-4-cachyos (x86_64), commit d5e4d17
- `day-01-rust-v1`: benchmarked 2026-11-04 on AMD Ryzen 9 3900X 12-Core Processor, Linux 7.3.0-4-cachyos (x86_64), commit d5e4d17
