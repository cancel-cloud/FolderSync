# Automatic verification on 35,000 files per side

FolderSync 0.1.20 · 16 December 2026 · Windows x64 · 12 logical processors · internal SSD

## Why the automatic pass takes longer

The manual pass can use ten comparison workers on this PC. It previews both trees and checks them again before applying the plan. The automatic pass uses at most two workers so foreground applications can keep running. For equal files, it hashes both trees once. It also runs second in this test, so it has 70,000 stored file identities to check for possible renames. The timing gap reflects both concurrency and database state.

The old engine deleted and rebuilt whole sides of the index and replaced common file records even when their values matched. The updated engine checks the complete ordered index against the fresh scan, refreshes the generation for identical trees and updates common records only when their values differ. When all stored identities remain in place and there are no pending rename links, one ordered identity check replaces repeated per-path queries. Missing or moved identities and pending links retain the full rename checks. A file's Windows identity and content now come from the same open handle.

## Automatic full verification

| Cumulative changes | Elapsed | CPU seconds | Mean CPU | Read MB | Write MB | Reads | Writes |
|:--|--:|--:|--:|--:|--:|--:|--:|
| 0.1.19 baseline | 58.507 s | 86.734 | 12.4% | 1,541.8 | 2,046.8 | 353,870 | 973,421 |
| Database and rename checks | 40.924 s | 69.719 | 14.2% | 1,401.6 | 263.7 | 319,693 | 104,336 |
| Also reuse handles and refresh matching index generations | 32.200 s | 54.672 | 14.1% | 1,327.7 | 207.3 | 301,722 | 79,200 |
| **0.1.20 with paced background scans** | **43.985 s** | **53.828** | **10.2%** | **1,327.8** | **207.3** | **301,748** | **79,200** |

The fastest trial raised average CPU use. The selected implementation lets each background scan worker rest for 16 ms after at least 32 ms of work and 16 entries. This keeps both workers available and leaves small incremental events outside the pacing loop. These intervals are a scheduling heuristic, not a CPU ceiling.

Combined logical I/O averaged 61.3 MB/s before and 34.9 MB/s after. Read throughput alone rose from 26.4 to 30.2 MB/s. Windows process counters include cached I/O. They cannot establish peak CPU, physical SSD traffic or drive busy time.

## Other operations

| Operation | Baseline | Selected implementation |
|:--|--:|--:|
| Manual Preview and Apply | 36.481 s | 24.777 s |
| Manual CPU seconds | 189.703 | 143.688 |
| Manual mean CPU | 43.3% | 48.3% |
| Manual read / write MB | 1,870.8 / 1,715.2 | 1,870.6 / 308.7 |
| One queued edit excluding debounce | 340 ms | 370 ms |

The foreground operation used less CPU time overall but a higher average share while active. The single edit examined eight entries, verified destination bytes and avoided a full scan in every trial.

## Method

Run the release example `profile_incremental` from the foldersync-engine package with no fixture argument at BelowNormal priority. On Windows the example prints process CPU time and logical I/O deltas to stderr and benchmark JSON to stdout. Mean CPU is process CPU time divided by wall time and 12 logical processors. MB uses decimal units.

Each build ran once with a fresh database and two new 350-directory trees. Manual verification hashed 1,330,560,000 bytes. Automatic verification scanned 70,700 entries and hashed 665,280,000 bytes. No file copies were needed for either full check. All four disposable directories were removed. The baseline was commit b9258ff with measurement instrumentation. Cache and desktop activity can affect these individual observations.
