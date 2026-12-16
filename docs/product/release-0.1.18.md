# FolderSync 0.1.18 security update

**16 December 2026 · Windows x64**<br>
[Release](https://github.com/cancel-cloud/FolderSync/releases/tag/v0.1.18) · [Dependency patch](https://github.com/cancel-cloud/FolderSync/commit/4ecbe1f98ef4ea4fc183694987c2bc6b761ee610) · [Updater patch](https://github.com/cancel-cloud/FolderSync/commit/fa4dd0c976321f143fa5d0346d4bfb895fad4d8c)

## What changed for users

FolderSync publishes a signed Windows installer directly. The updater previously also included an optional archive reader that this release format never needed. Removing it eliminated three advisories, including a critical one. Updating existing installations brings that change to the user's PC. It does not change task configuration, the sync engine, version retention or deletion policy.

## What the alerts meant

The starting point was [v0.1.17](https://github.com/cancel-cloud/FolderSync/commit/d2293093d9911676851e6bdb11f14b8e2247ba1d). GitHub initially listed 15 open alerts, including two critical findings in the same test dependency. After the first push, GitHub marked all 15 fixed and reported three ZIP alerts. Two additional Undici records, #9 and #11, appeared in the history as fixed. The final [Dependabot inventory](https://github.com/cancel-cloud/FolderSync/security/dependabot) showed **20 fixed, zero open, zero dismissed** on 16 December. Access to the inventory requires repository permissions.

| GitHub alerts | Dependency and scope | Resolution |
|---|---|---|
| #5, #6 · critical | Vitest pulled in Tinypool 1.1.1 for test workers. Both advisories concern worker options. | Upgraded Vitest from 3.2.7 to 4.1.12. Tinypool disappeared from the resolved graph. [First advisory](https://github.com/advisories/GHSA-85c8-ppgw-ccpr) · [Second advisory](https://github.com/advisories/GHSA-5gmw-xhrv-c9v3) |
| #2–4, #7 | Vitest and its mocker, including test-server file access and mock registration | Both now resolve to 4.1.12. |
| #8–13 | jsdom used Undici 8.12.1 in the browser test environment | Updated to 8.14.1 to cover TLS, WebSocket and response-handling advisories. |
| #15, #17 | ESLint used cross-spawn 7.0.6 to launch processes on Windows | Updated to 7.1.2. |
| #16 | ESLint, its configuration loader and TypeScript tooling used minimatch 10.2.6 | Updated to 11.0.13 and ran the repository lint checks. |
| #14 | Tauri, its runtime and Wry used cookie 0.18.2 | Updated to 0.18.3. The [nonce advisory](https://github.com/advisories/GHSA-8wcq-xq25-7fhm) concerns private cookies across process forks. The Windows graph used the default feature. |
| #1 | GTK 3 and WebKitGTK require GLib 0.18 on other platforms | Applied the upstream iterator fix to the pinned source. GLib is absent from the Windows x64 tree. |
| #18–20 | The updater included zip 4.6.1 by default | Removed the optional extractor. This removes exposure to [header inconsistencies](https://github.com/advisories/GHSA-m665-v7pm-7grj), [symlink handling](https://github.com/advisories/GHSA-q7v9-x93c-xqv3) and [authentication on early EOF](https://github.com/advisories/GHSA-8hxf-qr8p-62x4). |

The pnpm registry audit independently reported 20 findings initially, including a third critical finding in cross-spawn. It counts advisories differently from GitHub. Its totals should not be added to the GitHub count. The update also moved semver 6.3.1 and 7.8.5 to 6.3.2 and 7.8.6. The final audit reported zero known vulnerabilities. The overrides in [pnpm-workspace.yaml](../../pnpm-workspace.yaml) apply only to affected ranges. Recheck them when the parent packages change.

## Why the updater still works with direct installers

The [desktop manifest](../../src-tauri/Cargo.toml) disables the updater's default feature set and explicitly enables Rustls and system proxy discovery. In tauri-plugin-updater 2.14.0, the Windows extraction path dispatches directly to the executable handler when the ZIP feature is absent. The [manifest generator](../../scripts/update-manifest.ps1) already points to a raw NSIS executable. The [application checks](../../src-tauri/src/updates.rs) still pin the asset URL and version, require an explicit install request and defer installation while syncing. Do not switch future release assets to ZIP archives without revisiting this decision.

## Why GLib still says 0.18.5

The [GLib advisory](https://github.com/advisories/GHSA-wrw7-89jp-8q8g) lists 0.20.0 as fixed. The GTK 3 dependency chain requires the incompatible 0.18 series. The upstream 0.18 branch still passed an immutable reference to a C output parameter. The [local patch](../../vendor/glib/src/variant_iter.rs#L118) uses a mutable pointer binding and passes a mutable reference, matching [gtk-rs-core PR 1343](https://github.com/gtk-rs/gtk-rs-core/pull/1343). The package retains its real version and license.

All 121 files were compared against the official crate archive. Only those two lines differ. The original archive SHA-256 is `233daaf6e83ae6a12a52055f568f9d7cf4671dabb78ff9560ab6da230ce00ee5`. The patched iterator source SHA-256 is `a0f5ee8acb8faa089bcdfbc9a57372609fce7654026ccef7d9a224d05a654ccc`.

Cargo resolves this copy through the root [workspace patch](../../Cargo.toml). Local dependencies can be missed by registry scanners. Recheck upstream GLib advisories manually until the GTK stack supports a fixed release, then remove the patch and vendored source together. This Windows validation did not run GTK tests on Linux.

## Verification

- A frozen pnpm installation, TypeScript, ESLint, Rust formatting and the production frontend build passed. All 47 frontend tests ran with stylesheet processing enabled.
- Release-mode Rust tests covered 38 desktop and 22 engine cases. The separate release-only signature check requires the packaged installer.
- Seven integration suites exercised the native watcher, incremental discovery, restart and conflict recovery, Windows file safety, reviewed operations and sync modes. The previous release's forced-process-termination test was outside this run and remains a [known verification gap](release-0.1.17.md#verification-and-open-questions).
- The Windows dependency tree showed Rustls and system proxy support on the updater. The final Cargo lockfile contains no zip package. The pnpm lockfile contains no Tinypool.
- The production public key verified the version-bound signature on the 5,177,081-byte installer. The verifier rejected a copy with one modified byte. Installer SHA-256 is `80cd6d8065690f75c0b79de9793a7f2b3ad0d958232493c12a9f0faf37ca7c9a`. This check does not install over a user's running copy. Authenticode publisher signing remains separate.

### Inventory fingerprints

SHA-256 of the Git blobs, independent of Windows checkout line endings. The original files matched the starting commit. The final dependency tree is recorded at `fa4dd0c`.

| Path | v0.1.17 | v0.1.18 |
|---|---|---|
| Cargo.lock | `d42a625bb1e6fb29dbe55baf1d2693b3d4f0c19497fcff8c9a06b49d4daa78eb` | `44c336b3177cfa404d36858ba667fccfd53165e7c8762a99c1c9a5c359c359ab` |
| pnpm-lock.yaml | `861debb34893acbb0b009be0b1cf7e2cfb1fd96a1843f35de8883e5fbc68cca8` | `93941f6e116e268b5a030b2073c0a3135f785eb473aa35d65a4d01e9723a38dd` |
| package.json | `0807db0c6a9d65bffa4cdfc14165346a9f6b0a18fdd820c4e02875603dbea4b7` | `1c7144c48a3fe12cc60f0dd442b58db817b975755dac503a6955202d14cd3c70` |

A clean dependency scan is a point-in-time result. It cannot establish that an installation has never been compromised or that application code is free of vulnerabilities. Continue monitoring advisories and testing the updater with each release.
