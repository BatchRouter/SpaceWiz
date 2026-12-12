# SpaceWiz research and benchmarks

SpaceWiz grew from a parallel filesystem scanner into an interactive disk map, cache review and installed-app manager. The library separates directory traversal from scan publication and uses native filesystem metadata on [Windows](../src/scanner/windows.rs) and [Unix](../src/scanner/unix.rs). The Explorer can publish partial results while workers scan. After the initial scan, it watches for changes when supported and refreshes periodically on network locations and other unwatched paths. [Scanner source](../src/scanner.rs) · [Live scan source](../src/scanner/live.rs)

The 0.3.3 release audit examined filesystem boundaries, performance, and native uninstall behavior. It led to background preparation for very large Explorer views, handle-based directory traversal, cache eligibility checks, and faster reconciliation of large app selections. In 0.5.0, SpaceWiz adopted the shared Wiz desktop controls and Unix mount discovery. [0.3.3 release audit](release-audit-0.3.3.md) · [0.5.0 release notes](releases/0.5.0.md) · [CoreWiz](https://github.com/BatchRouter/CoreWiz)

## What was measured

The release audit compared synthetic fixtures on one Windows machine. Both builds used release profiles and the Windows GNU toolchain. The downloadable Windows application uses MSVC.

| Workload | 0.3.2 | 0.3.3 |
| --- | ---: | ---: |
| Open a million-entry folder, time on the UI thread | 259 ms | 0.076 ms |
| Same folder, time until entries are ready | 259 ms | 249 ms |
| Filter a million matching entries, time on the UI thread | 158 ms | 0.46 ms |
| Same filter, time until matches are ready | 158 ms | 191 ms |
| Reconcile 20,000 selected app rows | 950 ms | 17 ms |
| Scan 50,000 files in 100 directories, 8 workers and warm filesystem cache | 14.8 ms | 11.3 ms |

The UI timings exclude input delivery, drawing and GPU time. Scanner timings are for local storage with a warm filesystem cache. Both scanner builds returned the same file and byte counts with zero errors. [Complete fixture timings and method](release-audit-0.3.3.md#measured-on-windows)

Earlier documentation also reported two Windows scans on a single machine. One scan of the system drive found 2.44 million files in roughly 64 seconds. In a separate 276,000-file scan, three runs per worker setting gave median times of 3.4 seconds with eight workers and 18.1 seconds with one. Those observations depend on the directory tree, storage, filesystem cache and worker count. [Original 0.5.0 documentation](https://github.com/BatchRouter/SpaceWiz/blob/v0.5.0/README.md#explore-a-drive)

## How builds are verified

- The 0.5.0 GitHub Actions run passed formatting, native Clippy, tests and packaging on Windows x64, Linux x64, Intel Mac and Apple Silicon. The run also checked the universal macOS disk image. [0.5.0 run and job logs](https://github.com/BatchRouter/SpaceWiz/actions/runs/49008723678)
- The native release workflow runs 45 scans per architecture against an independent filesystem walk. The Unicode, empty-file, hard-link and directory-loop fixtures run with one worker, four workers, and eight workers with cross-filesystem traversal enabled. The script also checks missing paths and argument errors. [Scanner fixture](../scripts/check-scanner.py) · [Native workflow](../.github/workflows/native.yml)
- The release audit used disposable registrations for Windows uninstall tests, private Linux mount namespaces for mount-boundary tests, and isolated Linux package databases for removal and dependency checks. [Audit verification details](release-audit-0.3.3.md#verification)
- The release includes the package hashes, and the repository records how to verify downloads and build the scanner from source. [0.5.0 package hashes](https://github.com/BatchRouter/SpaceWiz/releases/download/v0.5.0/SHA256SUMS.txt) · [Build guide](../README.md#build-from-source)

Run the differential fixture locally with Python 3 and the standalone release scanner.

```sh
cargo build --locked --release --no-default-features --bin spacewiz-scan
python3 scripts/check-scanner.py target/release/spacewiz-scan
```

```powershell
cargo build --locked --release --no-default-features --bin spacewiz-scan
python scripts/check-scanner.py target/release/spacewiz-scan.exe
```
