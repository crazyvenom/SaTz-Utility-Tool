# Integrated release plan

All workstreams feed one public 1.0.0 release. Internal checks below are dependencies, not separate releases.

| Workstream | Snapshot status | Next proof |
|---|---|---|
| Product and design | 70 decisions and approved design captured | Review any future changes against numbered rows |
| Offline walkthrough | Simulated interactive HTML | Validate navigation, independent recording, quick actions and mobile width |
| Rust / Slint | Initial source for a read-only Windows dashboard, CPU and physical memory sampling, session summary, benchmark math and policy tests | Resolve dependencies, compile and compare counters on Windows |
| Data | Initial SQLite schema, no runtime integration | Wire repository and protected recovery storage |
| Optimization | Initial planning rules only | Fake adapter rollback, identity checks, disposable VM |
| Games | UI state only | Passive frame collection, GPU provider and paired benchmarks |
| Maintenance | Contracts only | Read-only process, drive, startup and package inventories first |
| Security | Contracts only | Restricted workers, report-only provider tests and consent audit |
| Local intelligence | Contracts only | Evidence-based rules before optional model integration |
| Packaging | Windows validation workflow defined, unrun | Lock dependencies, validate installer, portable layout, release signing and license inventory |

## Next engineering task

Run the Windows workflow, fix any compile or binding failures, and commit the resolved lockfile. Confirm CPU and RAM against an independent measurement. Implement GPU sampling with an explicit unsupported state. Before system tuning, build the journal recovery tests in TESTING.md. Gate 1.0 on all feature contracts, hardware testing and recovery verification.

## Snapshot evidence

Local checks cover the 70 rows, Markdown file links, manifest license, both database schemas and isolated JavaScript handlers. Visual browser tests are pending because Chromium was unavailable. No Windows or Rust results have been collected. The source includes tests for CPU deltas, percentile tails, session summaries, process protections and restoration conflicts. The dev version identifies source only.
