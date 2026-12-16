# Interrupted sync and a busy-machine benchmark

**Windows x64 · 16 December 2026**

## What stalled

The original crash tests launched a second copy of the test executable, watched a directory, attempted to kill the returned child, ignored any kill error and waited without a deadline. An observed launch had multiple processes with the same executable name. The reported test duration, time spent waiting for the launcher and files left on disk did not agree. One attempt ended with a Windows launch error. The available evidence does not establish which Windows component caused the delay.

The verification script now launches both test executables in list mode before running their nested process tests. The test writer reports readiness, opens staging files to read the live length and terminates **itself** during a partial write. Reading directory-entry metadata alone missed active writes in a local trial. The parent checks the exit code, the persisted Applying status and the partially written files against the staging journal **before** opening the engine. A timeout or normal worker exit fails the test. The parent no longer calls an unbounded wait after a failed kill. The observation deadlines start after process creation returns. An OS-level failure to start an executable can still prevent a test from running.

## Recovery behavior

| Interruption | What happens when FolderSync opens again |
|---|---|
| An existing file is being replaced | The original stays in place until the verified stage is published. Recovery removes the registered incomplete stage. |
| A parallel batch is partly complete | Published files stay visible. Missing stages and partial stages are reconciled. A new review can finish the remaining work. |
| The previous destination was displaced during an atomic replacement | Existing recovery logic preserves the displaced bytes or verifies an existing protected copy before discarding a duplicate. |
| A backup reached its final file name before the version catalog was updated | A new durable intent records the file identity, original path and expected digest. Recovery verifies it and restores the catalog entry. |
| Retention was interrupted | An existing verified version remains catalogued. If its file was already removed, recovery finishes removing the catalog record. |
| A watched drive was missing or replaced | Recovery defers cleanup on the wrong volume. A later preview retries registered work when the original folder identity returns. |

Recovery uses the recorded path and checks the relevant root. It does not sweep user directories for paths that happen to start with a temporary-file prefix. A failed metadata lookup is not proof of removal. Unregistered files are deliberately left alone. There is no safe way to infer ownership of every pre-existing orphan from its name.

The tests cover process interruption, restart, retry and recovery of version records. They do not prove safety after a physical drive failure, sudden power loss, unrelated software modifying recovery data or a storage device that fails to honor flush requests. Keep independent backups. Retention and the choice to disable file history still apply.

## 35,000 files per side

[Raw busy-machine result](benchmarks/incremental-0.1.18-busy.json) · [Earlier 0.1.9 result](benchmarks/incremental-0.1.9.json)

The release-mode harness used the **0.1.18 engine before the recovery edits**. It created two fresh trees on C: with 350 groups of 100 files per side. The two trees held 665,280,000 bytes of file content before indexing. The benchmark used a separate database. A backup and update were reported at the start. The process priority was lowered during setup, and local builds overlapped the run.

| Operation | Earlier 0.1.9 measurement | 0.1.18 under load |
|---|---:|---:|
| Full manual Preview and Apply, equal files | 42.861 s | 99.596 s |
| Full automatic reconciliation, equal files | 42.008 s | 74.086 s |
| Queue processing for one changed file | 337 ms | 1,922 ms |

The last timer starts after the native event is collected and queued. It excludes notification latency and the quiet period. The engine examined eight entries, issued one operation, verified the resulting bytes and required zero full reconciliations. The large-tree tests measured unchanged files, not a bulk copy of 35,000 files.

These are individual observations with different software and system load. They cannot isolate the effect of the backup, update, changes to worker limits or the recovery patch. For a comparable speed test, repeat on the same drive with the same build and power settings after other disk-heavy work ends. Use multiple trials and report the median separately.

Run `cargo run --release --locked -p foldersync-engine --example profile_incremental` for a fresh fixture. The harness prints JSON to stdout and cleans up its own fresh directory. It no longer overwrites the historical 0.1.9 report. Passing an existing fixture path explicitly opts into reuse and leaves that directory in place.

## Repeat after background work finished · 16 December 2026

We reused the exact 0.1.18 executable, started it at BelowNormal priority and waited for it to finish before compiling the next build. The backup and update had finished and most applications were closed. Each trial created fresh files on the same SSD.

| Operation | Busy | Quieter | Time saved | Reduction |
|:--|--:|--:|--:|--:|
| Manual Preview and Apply | 99.596 s | 36.480 s | 63.116 s | 63.4% |
| Automatic reconciliation | 74.086 s | 60.749 s | 13.337 s | 18.0% |
| One queued edit | 1,922 ms | 341 ms | 1,581 ms | 82.3% |

The edit finished within 4 ms of the historical 0.1.9 result. Automatic verification still took 18.741 seconds longer than in that older run. With one sample per condition, cache state and other system activity could account for some of the difference. The recovery patch came after this comparison.

[Busy run](benchmarks/incremental-0.1.18-busy.json) · [Quieter run](benchmarks/incremental-0.1.18-quiet.json) · [Release candidate and recovery details](release-0.1.19.md)
