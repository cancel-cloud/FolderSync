# FolderSync 0.1.19 · Recovery after interrupted transfers

16 December 2026 · Windows x64

## What changes on restart

A transfer can stop while a worker is writing a temporary file. FolderSync checks its staging journal and the identity of the original folder before removing a partial write. A completed file stays in place. If the drive is disconnected or a different drive occupies its path, reconnect the original drive and run Preview again. FolderSync retries pending recovery without sweeping the folder for similarly named files.

File history has a separate failure window. Writing a backup and recording it in the local database are separate operations. FolderSync now records the planned operation first. After a restart it can verify a published backup against the expected digest and restore its catalog entry. If retention already removed a version, recovery can finish updating the catalog. A failed metadata lookup leaves the decision pending.

The Windows tests force the writer to terminate during a partial write. They check the journal and staged bytes before recovery, then check the original destination, partial files and completed transfers after restart. The parent enforces deadlines so a failed termination cannot silently turn into a successful test. See the [stall investigation and recovery cases](crash-recovery-and-benchmark.md).

These checks cover process termination. Power loss, drive failure and unrelated changes to recovery data remain outside the test. Keep an independent backup.

## How much difference did the quieter desktop make?

| Operation | [0.1.18 busy](benchmarks/incremental-0.1.18-busy.json) | [0.1.18 quieter](benchmarks/incremental-0.1.18-quiet.json) | [0.1.19 quieter](benchmarks/incremental-0.1.19-quiet.json) |
|:--|--:|--:|--:|
| Manual Preview and Apply | 99.596 s | 36.480 s | 37.934 s |
| Automatic reconciliation | 74.086 s | 60.749 s | 64.811 s |
| One queued edit | 1,922 ms | 341 ms | 356 ms |

The first two columns used the same executable. After background work ended, the largest proportional change was an **82% reduction** for the queued edit. The candidate took 15 ms longer than the quieter 0.1.18 run for that edit. Its full checks took 1.454 and 4.062 seconds longer respectively. One run per condition cannot separate ordinary variation from a code change. Repeat alternating builds several times before drawing conclusions about a regression.

Each run created 350 directories of 100 files per side on the internal SSD, with 332,640,000 bytes per tree. Manual checks hashed 1,330,560,000 bytes across preview and apply. Automatic reconciliation hashed 665,280,000 bytes. Both checked equal trees, so these numbers measure verification rather than a 35,000-file copy.

For one edit, timing began after event collection and queueing, excluding debounce. All three runs examined eight entries, performed one operation, verified destination bytes and avoided a full reconciliation. Both repeat runs used separate temporary directories and databases. We confirmed both directories were removed.

[Original results and measured differences](crash-recovery-and-benchmark.md) · [Earlier 0.1.9 data](benchmarks/incremental-0.1.9.json) · [Small-file throughput](release-0.1.17.md)
