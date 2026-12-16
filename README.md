<div align="center">
  <img src="src-tauri/icons/128x128.png" width="88" alt="">
  <h1>FolderSync</h1>
  <p><strong>Keep two folders in sync on Windows.</strong><br>
  Review changes before you apply them, then let FolderSync watch for the next save.</p>
  <p>
    <a href="https://github.com/cancel-cloud/FolderSync/releases/download/v0.1.20/FolderSync_0.1.20_x64-setup.exe"><strong>Download for Windows x64</strong></a>
    &nbsp; · &nbsp; <a href="https://github.com/cancel-cloud/FolderSync/releases/tag/v0.1.20">Release notes</a>
    &nbsp; · &nbsp; <a href="docs/product/automatic-verification.md">Performance report</a>
  </p>
  <p>Windows x64 &nbsp; · &nbsp; Rust + Tauri 2 &nbsp; · &nbsp; English / Deutsch &nbsp; · &nbsp; <a href="LICENSE">MIT</a></p>
</div>

---

Connect a working folder to another drive, a USB disk or a reachable network share. FolderSync runs on your PC, keeps its index and file versions locally, and needs no account or cloud service. You can run it on demand, on a schedule or from the system tray.

**[New in 0.1.20](docs/product/automatic-verification.md)** · Faster full verification with fewer database writes and lower average background CPU use.

**[0.1.19 crash recovery](docs/product/release-0.1.19.md)** · FolderSync can resume cleanup after an interrupted transfer and recover verified file versions when a drive returns.

**[0.1.18 security update](docs/product/release-0.1.18.md)** · The updater now uses the signed Windows installer directly with ZIP support removed. Existing tasks and sync settings stay in place.

## How fast does a save sync?

In a local Windows benchmark, **one new file reached the other folder in 483 ms**. A burst of 100 small files took **2.25 seconds**, including a one-second wait for writes to settle.

| Workload | Before tuning | 0.1.17 | Elapsed time saved |
|:--|--:|--:|--:|
| One small file | 1.12 s | **483 ms** | 57% |
| 100 small files | 8.87 s | **2.25 s** | 75% |
| 100 small files, queue processing only | 7.62 s | **1.18 s** | 84% |
| Four 8 MiB files¹ | 3.48 s | **1.39 s** | 60% |

The 100-file workload used **36% less CPU time** and **92% fewer process write bytes**. FolderSync now records new-file transfers in batches, so workers spend less time waiting for the same database.

Small-file figures are medians of three trials using an indexed folder pair and an optimized Windows test harness. The starting build already had a one-second delay. **These are development measurements, not a comparison with the published 0.1.16 installer.** ¹ One trial per build. Local disk, network and antivirus behavior can change the results. [See the raw timings, method and limitations](docs/product/release-0.1.17.md#benchmark-record).

> [!TIP]
> For an existing monitored task, set **Debounce (seconds)** to **0** for automatic timing. An isolated save gets 400 ms to settle. Bursts, removals and renames get one second. A positive value keeps your chosen delay. New tasks default to automatic timing, with monitoring off.

<details>
<summary><strong>View the Windows dashboard</strong></summary>

![FolderSync dashboard showing folder pairs and task actions](docs/product/evidence/installed-dashboard.png)

Earlier installed build. The current version keeps run messages in a fixed status area.

</details>

### What happens with 35,000 files per side?

**Automatic verification finished 14.5 seconds sooner** across 70,000 files. FolderSync still read and hashed every file on both sides.

| Windows x64 · internal SSD | 0.1.19 | 0.1.20 | Change |
|:--|--:|--:|--:|
| Automatic verification | 58.507 s | **43.985 s** | 25% less time |
| Manual Preview and Apply | 36.481 s | **24.777 s** | 32% less time |
| Automatic CPU time | 86.734 s | **53.828 s** | 38% less |
| Average automatic CPU use | 12.4% | **10.2%** | Down 2.2 points |
| Automatic process reads | 1,542 MB | **1,328 MB** | 14% less |
| Automatic process writes | 2,047 MB | **207 MB** | 90% less |
| One queued edit | 340 ms | 370 ms | 30 ms longer |

Each column represents one release-mode run on fresh, identical trees. Windows process I/O includes cached data. The edit touched eight entries and skipped a full scan. Its timer excludes notification delivery and debounce.

[Full benchmark and trade-offs](docs/product/automatic-verification.md) · [Earlier busy and quiet desktop results](docs/product/crash-recovery-and-benchmark.md)

## Start with one folder pair

1. **Install** the [current-user installer](https://github.com/cancel-cloud/FolderSync/releases/latest). No Windows service or administrator account is required. The installer can provision Microsoft Edge WebView2 if missing. The updater verifies signed packages. The Windows executable and installer lack an Authenticode publisher signature.
2. **Choose two existing writable folders.** Try a disposable pair first. Give the task a name, choose a direction and check the [file filters](docs/help/filters.md).
3. **Preview** the proposed changes. Different pre-existing contents produce a conflict. Choosing a direction revises the plan. **Apply** is a separate confirmation, and changed inputs invalidate a stale review.
4. **Check the result**, then enable monitoring, sign-in or a schedule if needed. New, imported and duplicated tasks start with automatic triggers off.

| Mode | Use it when you want to… |
|:--|:--|
| **Two-way** | Edit either copy and reconcile changes in both directions. |
| **Copy** | Send changes from A to B while keeping extra files in B. |
| **Mirror** | Make B follow A, with deletion safeguards for destination-only files. |
| **Move** | Transfer from A to B and verify the destination before removing the source. Review is required. |

> [!WARNING]
> New two-way and mirror tasks select automatic deletion by default. Saving requires confirmation. The policy activates only after a successful full manual Preview and Apply. Once active, **emptying a reachable folder can empty its counterpart** without a quantity limit. An unavailable root never counts as a deletion. [Understand the deletion policy](docs/product/automatic-deletion.md).

## Everyday use

- **Recover a file** from Tasks → Details → Protected versions. For a deleted task, open Recovery. Turning off **Keep file versions** removes routine protection for future replacements and deletions. Retention is limited, and versions preserve contents without backing up ACLs or alternate streams.
- **Control background work** with pause, cancellation, retry and bandwidth settings. Manual transfers use 1–16 workers, defaulting to four. Automatic jobs use at most four, or two for plans containing large files. Full manual comparisons can use up to ten readers.
- **Keep the desktop quiet.** Closing the window normally leaves FolderSync in the tray. Settings can make Close quit instead. The tray tooltip shows activity. Notifications default to problems only, subject to Windows permissions and Do not disturb.
- **Manage tasks** in Tiles or List view. Disable clears pending automatic work. Delete removes the task and baseline while retaining both folders and protected versions. Create a new task to change established roots or mode.
- **Update** from Settings → Version. FolderSync checks at startup and every six hours. Installation requires your approval and an idle engine. Versions through 0.1.11 require a manual upgrade.

<details>
<summary><strong>Monitoring, storage and installation details</strong></summary>

Windows notifications identify changed paths. Incremental comparison reads affected entries and updates cached ancestors. Restart, missed events and uncertain roots trigger reconciliation. Healthy monitoring defaults to a daily safety check. An unavailable watcher falls back to five-minute checks. Manual Preview and Full content verification read both trees.

Local data lives in `%APPDATA%\FolderSync`. Protected copies use `versions\<task UUID>`. On migration, close the old app first. FolderSync keeps the old identifier directory as a recovery snapshot. Avoid running older builds afterward because edits to separate databases cannot be merged. Ambiguous migrations stop for review.

The installer option **Start FolderSync in the tray when I sign in** is off for a fresh installation. Silent installs accept `/S /STARTUP=1` or `/S /STARTUP=0`. Omitting the option preserves existing registration. Sign-in launches with `--background` and respects saved triggers. Uninstall removes sign-in registration and retains data unless removal is explicitly requested.

Use stable UNC paths. Real SMB transfer, reconnection and network notification behavior remain unverified. Review the [QA record](docs/product/qa-report.md) for other limitations.

</details>

## Build from source

Install Rust stable MSVC, Visual Studio C++ Build Tools, Windows SDK, Node.js and pnpm. Run these commands in PowerShell from the repository root.

```powershell
pnpm install --frozen-lockfile
./scripts/dev.ps1
./scripts/verify.ps1
./scripts/benchmark.ps1
./scripts/package.ps1
```

Packaging needs the [updater signing key](docs/product/github-updates.md). The NSIS installer is written to `target\release\bundle\nsis\`. The test suite uses disposable folders, including a process-interruption test during copy.

| Learn more | Guides |
|:--|:--|
| How it works | [Architecture](docs/product/architecture.md) · [Sync semantics](docs/product/sync-semantics.md) · [Reference mapping](docs/product/reference-matrix.md) |
| Performance history | [Automatic verification](docs/product/automatic-verification.md) · [Incremental discovery](docs/product/benchmarks/latest.json) · [35,000-file scans](docs/product/release-0.1.8.md) · [Watcher reliability](docs/product/release-0.1.9.md) · [Small-file batching](docs/product/release-0.1.17.md) |
| Releases | [GitHub Releases](https://github.com/cancel-cloud/FolderSync/releases) · [Update verification](docs/product/github-updates.md) · [Known work](TODO.md) |
