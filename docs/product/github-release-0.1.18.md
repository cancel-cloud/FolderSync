FolderSync 0.1.18 is a security update for Windows x64. Existing tasks, sync timing, file versions and deletion preferences stay unchanged.

The Windows updater now accepts the direct installer format FolderSync already publishes without loading a ZIP extractor. TLS, system proxy support, version-bound signature checks and the idle check before installation remain enabled. The release also updates the Rust cookie dependency.

The two original critical alerts affected Tinypool in the development test runner. Upgrading Vitest removed that dependency. Additional updates address mock registration, Windows process launching, network requests and pattern matching in development tools. A separate GLib fix covers the non-Windows GTK dependency chain.

GitHub reported zero open Dependabot alerts after rescanning main on 16 December 2026. The pnpm audit also reported zero known vulnerabilities. These checks cover known dependency advisories. They cannot rule out every security flaw.

Install via Settings > Version > Check for updates > Install now, or download FolderSync_0.1.18_x64-setup.exe. The updater verifies the signed package. The installer does not have a Windows Authenticode publisher signature.

Technical notes and test coverage
https://github.com/cancel-cloud/FolderSync/blob/v0.1.18/docs/product/release-0.1.18.md
