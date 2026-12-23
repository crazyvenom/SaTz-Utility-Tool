# Test strategy

Run cargo test --all-targets and cargo build --release on Windows. Run python tests/check.py for decision coverage, documentation links and SQLite constraints. Use python tests/browser.py with Playwright and Chromium for the offline walkthrough. Record environment and failed cases in the build log.

| Test | Procedure | Pass condition |
|---|---|---|
| Counters | Feed a first sample, normal deltas, counter reset and empty interval. Compare native readings over 60 s with system counters. | No false zero at startup, sane percentages or unavailable. |
| Recording | Toggle recording with gaming off. Change gaming state while recording, then stop. | Distinct states. Sample count and peak reflect recorded samples only. |
| Exit | In a disposable VM apply a temporary power change, exit, restart and repeat with interrupted execution. | Normal exit restores settings. Restart detects unfinished work. |
| Conflicts | Change an applied setting independently. Reuse a PID and replace a target file after review. | No stale write, termination or deletion. Explain the conflict. |
| Threat review | Use engine mocks returning conflicting reports, absent engines, quota errors and stale definitions. | Report uncertainty. Zero file changes or uploads without separate approval. |
| Privacy | Run offline scans and inspect requests. Inspect exported settings. | No online calls for offline scans. No secrets or privileged approvals in exports. |
| Memory | Simulate high cache use with available memory and an active game. | No forced flushing or gaming interruptions. |
| Lifecycle | Verify no launch at boot, overlays, toast messages, scheduler jobs, tray agents or remaining processes. | Reminders and updates appear inside the app on launch only. |
| Failure | Simulate read-only portable media, full disk, failed backup, unsupported GPU and canceled UAC. | No high-risk writes, invented readings or false success. |
| UI | Compare concept C at target size and test keyboard, scaling and small displays. | Focus visible, all actions reachable, no clipped metrics. |
| Delivery | Verify both packages on fresh Windows 10 x64 VM. Test upgrade, cancel and uninstall. | Preserve preferences and recoverable data. No unsigned automatic installation. |

Use disposable fixtures for write tests. Run benchmark comparisons only after safety checks. No live malware or destructive testing on the personal PC.

## Automated coverage

The workflow runs release-mode Rust tests, creates a real Slint window with software rendering, checks CPU and RAM acquisition, exercises recording and local history, then visits all eight panels. It repeats this for the portable directory and a temporary installation. The workflow also runs the HTML preview tests independently. These tests do not perform an actual close request, scan personal files, change Windows power plans or exercise physical NVIDIA hardware.
