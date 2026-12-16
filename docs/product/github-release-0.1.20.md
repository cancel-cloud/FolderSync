FolderSync 0.1.20 speeds up full folder checks while keeping background scans limited to two workers.

In a Windows SSD test with 35,000 unchanged files per side, automatic verification took 44.0 seconds, down from 58.5 seconds. Manual Preview and Apply took 24.8 seconds, down from 36.5 seconds.

• Average background CPU use fell from 12.4% to 10.2%. Process write volume fell by 90%.
• FolderSync avoids rewriting unchanged index records and reuses the same file handle for identity checks and hashing.
• Full verification still hashes every file. Missing or moved identities and pending rename links trigger the full rename checks.

These are individual test runs. A single queued edit took 370 ms versus 340 ms previously, excluding event delivery and debounce.

Read the benchmark and trade-offs at https://github.com/cancel-cloud/FolderSync/blob/v0.1.20/docs/product/automatic-verification.md
