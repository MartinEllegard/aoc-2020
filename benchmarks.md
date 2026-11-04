# Benchmarks

Generated from `benchmarks.json` by `just bench <day>` / `just bench-all` / `just benchmarks [mode]`. In-process columns time `process()` only; Wall is hyperfine's whole-process time when hyperfine was installed. Rank and ×fastest compare medians within one day and part. Numbers from different machines are not comparable; see Runs.

## Results

| Day | Part | Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|---:|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 01 | 1 | 1 | `day-01-rust-v2` | 1.86 µs | 1.00× | 1.82 µs | 1.87 µs ± 190 ns | 2.23 µs | 99900 | 8.00 KiB | 520 µs ± 29.2 µs |
| 01 | 1 | 2 | `day-01-fsharp-v1` | 4.68 µs | 2.51× | 4.43 µs | 4.83 µs ± 1.96 µs | 7.00 µs | 99900 | 8.59 MiB | 1.75 ms ± 50.2 µs |
| 01 | 1 | 3 | `day-01-rust-v1` | 6.89 µs | 3.70× | 6.48 µs | 6.96 µs ± 476 ns | 8.83 µs | 99900 | 16.0 KiB | 543 µs ± 32.9 µs |
| 01 | 1 | 4 | `day-01-go-v1` | 12.1 µs | 6.47× | 10.6 µs | 13.1 µs ± 6.28 µs | 43.0 µs | 75970 | 4.69 MiB | 984 µs ± 97.1 µs |
| 01 | 2 | 1 | `day-01-rust-v1` | 6.22 µs | 1.00× | 6.18 µs | 6.27 µs ± 415 ns | 7.76 µs | 99900 | -32.0 KiB | 525 µs ± 30.4 µs |
| 01 | 2 | 2 | `day-01-rust-v2` | 6.61 µs | 1.06× | 6.27 µs | 6.66 µs ± 417 ns | 8.28 µs | 99900 | -20.0 KiB | 532 µs ± 33.8 µs |
| 01 | 2 | 3 | `day-01-go-v1` | 6.73 µs | 1.08× | 6.35 µs | 7.36 µs ± 5.95 µs | 15.7 µs | 99900 | 4.04 MiB | 987 µs ± 95.7 µs |
| 01 | 2 | 4 | `day-01-fsharp-v1` | 9.90 µs | 1.59× | 9.70 µs | 10.1 µs ± 2.14 µs | 13.9 µs | 98345 | 8.84 MiB | 1.75 ms ± 45.4 µs |

## Runs

- `day-01-fsharp-v1`: benchmarked 2026-11-04 on AMD Ryzen 9 3900X 12-Core Processor, Linux 7.3.0-4-cachyos (x86_64), commit e808d54
- `day-01-go-v1`: benchmarked 2026-11-04 on AMD Ryzen 9 3900X 12-Core Processor, Linux 7.3.0-4-cachyos (x86_64), commit e808d54
- `day-01-rust-v1`: benchmarked 2026-11-04 on AMD Ryzen 9 3900X 12-Core Processor, Linux 7.3.0-4-cachyos (x86_64), commit e808d54
- `day-01-rust-v2`: benchmarked 2026-11-04 on AMD Ryzen 9 3900X 12-Core Processor, Linux 7.3.0-4-cachyos (x86_64), commit e808d54
