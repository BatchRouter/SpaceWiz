# `swz` disk-usage benchmark

On Linux, build the release binary and run the disposable fixture with Python 3 and GNU coreutils 9.4.

```sh
cargo build --locked --release --no-default-features --bin swz
python3 scripts/benchmark-swz.py --swz target/release/swz
```

The fixture writes 50,000 one-byte files across 100 subdirectories under a temporary directory. It compares `-sB1` for allocated bytes and `-sb` for apparent bytes, checks that the tools agree on the totals, and deletes the fixture when it finishes. Each tool gets two warm-up runs followed by seven timed runs with alternating tool order. The timings include process startup. Pass `--du` to select an alternative GNU `du` executable and `--baseline-swz` to include an earlier build. [Benchmark source](../../scripts/benchmark-swz.py)

## Measured results

On December 14, 2026, we ran the fixture in an x86-64 Docker Linux container on a Windows host. The fixture used the container’s overlay filesystem. Both `swz` binaries were built with Rust 1.93.1 in release mode. The baseline was `df85c56` and the optimized build was `66cf21d`, which reuses the walker’s pathname for each ordinary entry.

| Workload | GNU `du` 9.4 median (range) | Baseline `swz` median (range) | Optimized `swz` median (range) |
| --- | ---: | ---: | ---: |
| Allocated bytes | 838.72 ms (650.84–1,190.82) | 922.12 ms (715.09–1,405.57) | 553.57 ms (318.52–617.32) |
| Apparent bytes | 994.58 ms (665.16–2,026.78) | 694.01 ms (549.19–1,455.72) | 538.62 ms (394.93–569.33) |

All three tools reported 206,032,896 allocated bytes and 50,000 apparent bytes. The earlier baseline-only comparison on the same host recorded medians of 190.68 ms for GNU `du` and 205.45 ms for `swz` in allocated mode, and 250.87 ms and 245.41 ms in apparent mode. Host load varied between sessions. These measurements cover the generated tree with a warm filesystem cache. Performance also depends on the filesystem, storage, and directory layout.
