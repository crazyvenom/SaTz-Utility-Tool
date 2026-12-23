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

## What the release checks prove

- Run python tests/acceptance.py and node tests/preview.cjs alongside tests/check.py. The Python checks verify scope numbering, schema constraints, handler references and distribution policy. They do not exercise each command.
- Windows unit tests cover additional scenarios including protected settings import, sustained pressure with gaming suppression, baseline separation, session expiry cascades, excluded packages, scanner failure states, adapter undo and encrypted recovery. Recovery uses harmless temporary text, hard links, added streams, destination conflicts and a changed sealed copy.
- The Windows smoke test uses fresh data directories, renders with the software backend at scale factors 1, 1.25 and 1.5 across the three launches, checks dashboard color regions and records for three seconds. It requires persisted samples. Inspect the separate browser job for walkthrough results.
- Before distribution, run the manual matrix above on Windows 10, verify optional engines with harmless test fixtures and validate administrator prompts, recovery, installation and upgrade on disposable systems. Record failed and skipped checks separately. Test both games on target hardware following PERFORMANCE.md. Do not publish private reports.
- A synthetic 1,000-interval trace with one 25 ms spike exercises the CSV-to-database path against the isolated smoke profile. It verifies the slow second and nearby CPU reading. This fixture cannot validate the clock offset on a live PresentMon capture or demonstrate an actual FPS improvement.

## Private acceptance on the gaming PC

Public distribution stays on hold until the feature work is complete and the owner has tested the candidate privately. GitHub Actions on a public repository is for build validation only. Keep the candidate, results, game traces and personal diagnostics out of the repository.

1. Test a clean Windows 10 installation and the portable copy separately. Check keyboard focus with Tab, Enter and Space. Compare the Classic dashboard at the actual display scale. Switch Quick actions to Gaming, switch profiles and confirm the original choices return.
2. Use harmless fixtures for scanning. Check missing engines, a cancelled scan and Local only. Verify an incomplete result stays inconclusive. Do not disable Windows Security. Confirm Stop scan ends the app's scanner command. Windows may continue its own operations.
3. With the app idle record the original power plan. Toggle Gaming Mode manually and confirm the plan after exit. Test cancellation, an unsupported plan, and externally changed settings on a disposable VM first.
4. Follow [the benchmark protocol](PERFORMANCE.md). Gaming → Private trials explains the six CSV files. Select Valorant or MuMu and use Trial results outside Gaming Mode. Keep the two game sets in different folders. Use the same display refresh for the whole set. Repeat after any display upgrade.
5. Review results locally. Record crashes, missing readings, regressions and unresolved recovery issues before considering release. Approval is a separate step. Do not publish reports from the PC.

### Private build 0.9.0-private.1

The [Windows validation run](https://github.com/crazyvenom/SaTz-Utility-Tool/actions/runs/51377650628) for commit ec96cd2489193e33b5f4fc72345ed42f0719bcbc passed both jobs. The release-mode Rust suite contains 45 tests. It covers worker shutdown using a live helper with a delayed write, non-overwriting trial export and profile separation. The delivery step checked the asset lengths and GitHub digests. The unpublished draft includes the dependency lockfile. Routine CI has returned to read-only repository contents and does not distribute binaries.

The test machine was a hosted Windows Server 2022 runner. Live gameplay, external scanner verdicts, driver changes and repairs were not tested on the target Windows 10 PC. The [remaining gates](ROADMAP.md) still apply.

### Private build 0.9.0-private.2

The [Windows test and delivery run](https://github.com/crazyvenom/SaTz-Utility-Tool/actions/runs/51385384461) for 52afad79edfde1bb4ca41e5d3ba7b2089e26b205 passed the 48 Rust tests, dashboard startup, PC inventory check, portable startup and installer lifecycle. It also downloaded the staged standalone executable through GitHub, matched its SHA-256 to the tested binary and ran the dashboard smoke test on that downloaded copy. Validation used a Windows Server 2022 runner. Windows 10 gameplay, NVIDIA monitoring, live engine coverage and machine-specific changes still need separate acceptance. The release remains an unpublished draft.

### Private build 0.9.0-private.3

The [Windows validation and delivery run](https://github.com/crazyvenom/SaTz-Utility-Tool/actions/runs/51417124362) for 39f10a0305935f8cb8d6c7bdf44e0d4060819c66 passed the Rust suite, live dashboard launch, portable startup, installation and removal. The delivery step downloaded the standalone EXE, verified its SHA-256 and repeated the smoke tests.

The hosted desktop limits window size, so the exact pixel checks render the native dashboard offscreen. They cover 1920 × 1017 at 100%, 125% and 150%, 1920 × 1080 at 100% and 200%, and 1586 × 992, 1240 × 790 and 1366 × 705 at 100%. The draft includes a sample-data rendering at 1920 × 1017. Visual review confirmed the header, navigation, profile controls, cards and action labels are aligned. Windows 10 display and gameplay acceptance remain pending. The unsigned build remains a draft.
