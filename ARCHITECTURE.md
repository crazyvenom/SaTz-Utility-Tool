# Architecture

## Runtime design

A single manually launched Rust process owns the Slint event loop. Start in Dashboard with Gaming off. Components below describe the release design. Use [Roadmap](ROADMAP.md) to distinguish working code from interfaces to implement.

```mermaid
flowchart TD
    UI[Slint views] --> Commands[Typed commands]
    Commands --> Session[Session controller]
    Commands --> Scans[Manual scanner]
    Session --> Policy[Approval and protection rules]
    Policy --> Journal[Recovery journal]
    Journal --> OS[Windows adapters]
    OS --> Verify[Read back changes]
    Verify --> Journal
    Sensors[Read-only samplers] --> Buffer[Bounded sample queue]
    Buffer --> UI
    Buffer --> Reports[Recorder and benchmarks]
    Reports --> Store[Local SQLite]
    Journal --> Store
    Scans --> Review[Per-engine results]
    Review --> UI
```

## Responsibilities

- Bind UI events to typed commands. Keep filesystem walks, model inference, operating system calls that can block and recording off the UI thread. Discard stale display samples. Never drop a mutation result.
- Each sampler returns monotonic time, source, unit, value or unavailable reason. Compute CPU from counter deltas. Bound chart history to the visible window. Use passive presentation events where supported and manual process selection.
- Track gaming and recording as distinct states. Gaming uses Off → Reviewing → Applying → Active → Restoring → Off. Failed rollback becomes Recovery needed. No automatic game detection. Recording uses Idle → Armed or Recording → Flushing → Idle. Spike mode keeps a bounded pre-event buffer.
- Each proposed action carries a stable target identity, old and requested states, impact, approval, reversibility and verification method. Persist intent before applying. Read back before marking applied. On failure restore only completed actions in reverse order. For a crash between write and verification compare observed state against both snapshots. Never overwrite unrelated external changes.
- On normal close stop accepting work, cancel scans, flush recordings, restore temporary actions, report unrecovered entries, release owned workers and exit. On restart reconcile pending changes before accepting another optimization. Closed applications and deleted files cannot be reconstructed from a settings journal.
- Scan workers stream hashes from read-only handles. Treat archives and process metadata as untrusted input. Engine adapters return clean, detected, suspicious, skipped or error with definition age. The reviewer owns actions. Online reputation goes through a separate consent and quota boundary.
- Keep optional models in a restricted worker with no administrator capabilities, command access or remote fallback. Provide sanitized measurements only. Stop the owned model on gaming activation. Never stop an external user-managed model server.

## Storage

Installed data lives under the user's local application data directory. Portable non-secret data can live beside the executable. Never trust portable data as elevated instructions. Store privileged journal entries in a protected local directory with verified ownership. Store secrets separately via Windows credential protection. Use transactional schema migrations and back up before upgrade.

| Data | Initial retention |
|---|---|
| Hardware samples | 7 days |
| Diagnostic logs | 14 days |
| Recorded sessions | 30 days |
| Benchmarks, scan reports, optimization history | 90 days |
| Recovery records, quarantine, driver backups, preferences | Until explicit review |

Make periods configurable. Expire history at launch. Exclude pending recovery rows from pruning. An imported JSON preference file cannot supply commands, overwrite protected targets or grant approvals.

## Integration sequence

Start with read-only CPU/RAM and local session observations. Validate Windows counters and UI before attaching the change executor. Introduce adapters one at a time behind test doubles. Use Inno Setup for installation and a separate portable layout. Build both from the same reviewed commit. No intermediate public releases.
