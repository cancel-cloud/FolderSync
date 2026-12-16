FolderSync 0.1.19 improves recovery after a sync is interrupted.

• FolderSync checks recorded temporary files against the original folder before cleanup. If a drive is missing, a later preview retries recovery when it returns.
• Verified file versions can reappear in history after an interruption between writing the backup and updating the catalog.
• New Windows tests stop the writer during single and parallel transfers and check the files after restart.

The updated 35,000-file benchmark separates desktop load from release changes. On the same 0.1.18 build, one queued edit took 341 ms after background work finished, down from 1,922 ms under load. This excludes event delivery and debounce.

Full results and recovery limits are at https://github.com/cancel-cloud/FolderSync/blob/v0.1.19/docs/product/release-0.1.19.md
