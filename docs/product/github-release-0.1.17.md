FolderSync 0.1.17 syncs isolated saves sooner and reduces database writes during bursts of new files.

What changed

- New tasks use automatic timing. FolderSync waits 400 ms after an isolated create or edit and one second after bursts, removals or renames. Further changes restart the wait.
- Existing delays stay in place. To opt in, set Debounce (seconds) to 0 and save the task. Monitoring remains off until enabled.
- New files share database commits in batches of up to 128 operations. FolderSync still verifies staged contents before publishing each file.
- Automatic sync uses at most four transfer workers, or two when a plan includes a file of 1 MiB or larger. Background scans and validation use up to two readers. Manual transfer limits stay configurable.
- The tray and background worker reuse unchanged settings. The dashboard looks up each task's status once per row.

Local Windows results

In three trials with an indexed folder pair, the median time for one small file fell from 1.12 seconds to 483 ms. A burst of 100 small files fell from 8.87 to 2.25 seconds, using 36% less CPU time and 92% fewer process write bytes. The starting development build already used a one-second delay. These measurements do not compare two published installers. Results vary by storage and workload.

Known limitation: The forced-termination test stalled on the development machine. Two temporary staging files remained in an interrupted test folder. Controlled restart and cancellation tests passed. Abrupt termination still needs verification on another Windows system.

Read the full benchmark and engineering notes at https://github.com/cancel-cloud/FolderSync/blob/v0.1.17/docs/product/release-0.1.17.md

Installation

Windows x64, current user. Download FolderSync_0.1.17_x64-setup.exe or open Settings > Version > Check for updates > Install now. The updater verifies a signed package. The installer does not have a Windows Authenticode publisher signature.

Existing versioning and deletion settings stay in place. Automatic deletion can propagate all proven removals after a full manual baseline. Check the first result before enabling monitoring on important folders.
