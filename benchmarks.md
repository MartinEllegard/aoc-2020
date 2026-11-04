# Benchmarks

Generated from `benchmarks.json` by `just bench <day>` / `just bench-all` / `just benchmarks [mode]`. In-process columns time `process()` only; Wall is hyperfine's whole-process time when hyperfine was installed. Rank and ×fastest compare medians within one day and part. Numbers from different machines are not comparable; see Runs.

## Results

| Day | Part | Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|---:|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 01 | 1 | 1 | `day-01-rust-v1` | 6.89 µs | 1.00× | 6.49 µs | 6.95 µs ± 423 ns | 8.52 µs | 99900 | -40.0 KiB | 537 µs ± 34.7 µs |
| 01 | 1 | 2 | `day-01-go-v1` | 11.9 µs | 1.73× | 10.5 µs | 12.9 µs ± 5.93 µs | 41.7 µs | 76791 | 6.14 MiB | 983 µs ± 97.7 µs |
| 01 | 2 | 1 | `day-01-rust-v1` | 6.26 µs | 1.00× | 6.20 µs | 6.31 µs ± 464 ns | 7.76 µs | 99900 | -4.00 KiB | 524 µs ± 34.8 µs |
| 01 | 2 | 2 | `day-01-go-v1` | 6.74 µs | 1.08× | 6.33 µs | 7.39 µs ± 4.45 µs | 15.9 µs | 99900 | 5.85 MiB | 983 µs ± 95.7 µs |

## Runs

- `day-01-go-v1`: benchmarked 2026-11-04 on AMD Ryzen 9 3900X 12-Core Processor, Linux 7.3.0-4-cachyos (x86_64), commit 7b3e4ba
- `day-01-rust-v1`: benchmarked 2026-11-04 on AMD Ryzen 9 3900X 12-Core Processor, Linux 7.3.0-4-cachyos (x86_64), commit 7b3e4ba
