# FolderSync · Faster saves and lower background I/O

**16 December 2026 · Windows x64 · v0.1.17**<br>
[Source at release](https://github.com/cancel-cloud/FolderSync/tree/v0.1.17) · [Release notes](https://github.com/cancel-cloud/FolderSync/releases/tag/v0.1.17) · [Changes since v0.1.16](https://github.com/cancel-cloud/FolderSync/compare/v0.1.16...v0.1.17)

## Summary for my project journal

The goal was to make an ordinary save feel immediate without slowing down the computer during a large copy. A first test showed Windows already notified FolderSync in less than a millisecond. Yet 100 tiny files took 6.29 seconds to reach the other folder. The useful question became **what happens between notification and verified delivery?**

There were two distinct problems. An isolated save waited behind a fixed timer. A burst of saves made several transfer workers compete for the same database writer. Giving isolated saves a shorter delay and grouping durable writes lowered the median for a single file to **483 ms** and the median for 100 files to **2.25 s**. The second change also cut the CPU time and write traffic required to finish the job.

The most reusable lesson is to measure each stage separately. A very fast callback tells us little about the time at which the person using the other folder can open a verified copy.

## Decisions and reasons

### 1. Keep the existing Windows watcher

I reviewed [T3 Code's desktop package](https://github.com/pingdotgg/t3code/blob/main/apps/desktop/package.json) and [Windows build script](https://github.com/pingdotgg/t3code/blob/main/scripts/build-desktop-artifact.ts). Their Electron and NSIS packaging work addresses installation overhead. FolderSync's Rust engine already receives Windows directory events through the native notify backend. Replacing the desktop shell would leave the measured delay in place.

The collector keeps unique dirty paths. The first event in a batch sends a nonblocking signal through a channel with capacity one. If another wake is already pending, the paths remain in their collectors. The background worker can wake immediately when idle. A one-second timeout keeps schedules, configuration and watcher health checks running even without notifications. Active batches retain a 250 ms polling cadence, shortened when a deadline is closer.

### 2. Give a single save a shorter wait

The original new-task default was 20 seconds. An intermediate build used one second. The new default is **0**, which selects automatic timing. Positive saved values remain explicit delays in seconds.

| Incoming work | Automatic quiet period | Reason |
|---|---:|---|
| One path created or edited, no work pending | 400 ms | A short pause absorbs common save sequences. |
| Several paths or more changes during the wait | 1 s from the latest batch | Group repeated writes and reduce duplicate work. |
| Removal, rename, incomplete pair or uncertain observation | 1 s | Give related events time to arrive and retain reconciliation safeguards. |

A quiet period cannot prove that a writer is finished. Validation, staging, digest verification and stale-input checks still protect the transfer. Continuous changes can postpone execution. These timings describe a monitored task after initial indexing. Startup, retries, paused tasks and review-required work have separate constraints.

### 3. Batch the bookkeeping around new files

Previously each new file required a staging registration, staging cleanup and completion transaction. With 100 new files, that meant roughly 300 per-file commits in addition to run-level work. Several threads performed useful file work in parallel, then waited to write SQLite state.

One instrumented trial recorded 3.31 worker-seconds registering stages, 1.84 clearing them and 4.26 recording completion. Staged-file flushes took another 0.81 worker-seconds. These are accumulated durations across overlapping workers, including contention. Adding them does not give elapsed time.

For eligible parallel copies, the coordinator now works in groups of up to 128 operations.

1. Persist the operation intents and reserve unique staging paths before workers create files.
2. Let workers recheck inputs, write their own staged files, flush, verify the staged bytes and publish each verified destination.
3. Collect the final observations. In one transaction, record completed operations and baselines and clear reservations for stages confirmed absent. Successful siblings are recorded even when another worker fails.
4. Keep surviving staging records for startup recovery. Replacements and moves retain separate protection for displaced or original content.

The batch boundary applies to database records. Files become visible individually. SQLite still uses full synchronous durability, and the engine still flushes staged contents. A crash may leave pending records that require recovery. The queue and watcher event count are cleared together after successful processing.

### 4. Reduce contention with foreground work

Automatic validation and full scans use at most two readers. Automatic transfers respect the configured maximum and cap it at four workers, or two if the plan includes an entry of at least 1 MiB. The large-file threshold applies to the whole plan. The bandwidth budget is still shared. Manual runs keep their configured worker limits.

The hash and transfer paths size buffers to the file when its length is available, between 4 KiB and 256 KiB. Smaller files avoid repeatedly allocating and initializing a large buffer. These limits control concurrency. They do not guarantee a fixed CPU percentage or disk utilization.

### 5. Stop repeating idle work

The background worker used to reload tasks and settings and then read the tasks again for scheduling. The tray also reloaded task names and language every second. Both now check an in-memory SQLite change counter and refresh cached data after local writes or at most 30 seconds later. The periodic refresh covers changes from other connections. Scheduled tasks still check their next occurrence. Watcher health probes and safety reconciliations continue.

The dashboard builds a memoized task-ID index when statuses change and reuses a single status per row. In a separate synthetic test with 1,000 tasks, median status lookup work including index construction fell from 29.95 ms to 0.27 ms. That measures just the lookup work, excluding React layout and painting.

## Benchmark record

**Baseline.** The comparison starts after the event wake-up change and the intermediate one-second default. The baseline and tuned builds were both local development builds. A separate earlier trial produced the original 6.29-second observation. It is not part of the three-trial median.

**Method.** A disposable Rust release-mode harness created two local folders, an isolated database and an initial synchronized baseline. It started the native watcher, created files in A, polled and queued changes, waited for the quiet period, and ran the real engine queue. Each trial used fresh file names within the same pair. After timing, the harness checked the copied byte count and compared every destination with the expected contents. The harness waited for all source writes before draining the first batch. A live desktop worker can receive changes during a burst.

**Timing.** Elapsed time starts before the first source write and ends when queue processing returns. Queue time excludes source creation, event collection and the quiet period. Process counters start after source generation and end before the final test assertions. Windows GetProcessTimes supplies combined kernel and user CPU time. GetProcessIoCounters reports logical process transfers, including database and cached I/O. It cannot establish physical SSD writes, device busy time, battery consumption or whole-PC CPU usage.

| Workload | Starting trials (ms) | Tuned trials (ms) | Median change |
|---|---|---|---:|
| One 5-byte file | 1,083 · 1,349 · 1,120 | 477 · 483 · 483 | −57% |
| 100 × 5-byte files | 5,144 · 16,852 · 8,871 | 2,169 · 2,298 · 2,250 | −75% |
| Queue only, 100 files | 4,085 · 15,620 · 7,621 | 1,110 · 1,222 · 1,184 | −84% |
| Four 8 MiB files | 3,481 | 1,392 | One trial each |

The slowest starting trial took more than three times as long as the fastest. All three tuned 100-file trials finished sooner than the fastest starting trial. Three runs are still too few to predict a worst-case delay.

| 100-file process counters | Starting median | Tuned median | Reduction |
|---|---:|---:|---:|
| CPU time | 2,750 ms | 1,750 ms | 36% |
| Bytes read | 19,287,868 | 85,820 | 99.6% |
| Bytes written | 12,696,364 | 1,042,860 | 92% |
| Read operations | 6,112 | 1,424 | 77% |
| Write operations | 6,011 | 606 | 90% |

For the four 8 MiB files, CPU time fell from 531 to 328 ms. Process reads stayed near 236 MB and writes **increased** from 34.14 to 35.06 MB. The large reduction in database traffic for tiny files does not extend to every workload. Verification reads remain visible on large copies.

A separate loop of 1,000 unscheduled configuration checks took 116 ms elapsed and 109 ms CPU before caching. The tuned loop fell below the timer resolution. It ran within one cache lifetime, so it excludes periodic refreshes. It is not an idle desktop power measurement.

## Verification and open questions

The 131-file regression crosses the batch boundary in both directions and checks destination bytes, completed journal records, common baselines and an empty staging table. Other checks cover cancellation, destination races, version protection, rename history, root changes, bandwidth sharing and adaptive delays. A restart fixture covers two partial files plus two unused staging reservations and verifies all four copies after retry.

The separate test that deliberately kills a worker process stalled in this Windows environment. A rerun without that case passed. An interrupted fixture retained two partial files without matching staging records. The cause was not established. The controlled restart test covers registered stages only. Recheck abrupt termination on a clean Windows host, including whether unregistered stage files remain. Never delete an arbitrary file based on a staging prefix alone.

The frontend suite ran without stylesheet processing after a Vitest timeout. The production build separately compiled the styles. Temporary benchmark code, installer-independent test copies and generated benchmark data were removed. Regression cases remain in the existing source modules.

### Next measurements worth keeping

- Repeat with a signed-off installer on a second Windows PC. Record median and 95th-percentile latency over more trials, including slow multi-write saves and atomic editor replacements.
- Compare foreground app responsiveness, physical disk utilization and CPU over a sustained idle interval and a large transfer. Lower total CPU time can still coincide with higher instantaneous CPU usage.
- Repeat on USB and SMB, including interruption and reconnection. The current results are local only.
- Track first-index time separately from the time to propagate an edit to a previously indexed folder. Compare other products only with matching verification, versioning and durability settings.

## Code map

| Concern | Implementation |
|---|---|
| Native events and quiet periods | [watch.rs](../../crates/sync-engine/src/watch.rs) · [background.rs](../../src-tauri/src/background.rs) |
| Database batching and verified copies | [parallel.rs](../../crates/sync-engine/src/parallel.rs) · [engine.rs](../../crates/sync-engine/src/engine.rs) · [transfer.rs](../../crates/sync-engine/src/transfer.rs) |
| Queue, scanning and idle metadata | [automation.rs](../../crates/sync-engine/src/automation.rs) · [fs.rs](../../crates/sync-engine/src/fs.rs) · [progress_runtime.rs](../../src-tauri/src/progress_runtime.rs) |
| Task settings and dashboard | [App.tsx](../../src/App.tsx) · [types.ts](../../src/types.ts) · [model.rs](../../crates/sync-engine/src/model.rs) |
