# SaTzCore · SaTz-Utility-Tool

Utility tool for Windows

A personal Windows gaming and maintenance utility. The first public release target is **1.0.0**. The development workflow packages an installer and a portable EXE after compilation. These builds are unsigned and incomplete. See [delivery status](ROADMAP.md) for the limits.

![Approved design showing sample numbers](assets/dashboard.png)

## Start here

Open **preview.html** from the extracted directory for an offline walkthrough. It uses simulated readings and changes nothing on the computer. Keep the assets folder next to it. The native prototype has a separate scope described in [Roadmap](ROADMAP.md).

| Question | Source of truth |
| --- | --- |
| What did we decide? | [70 decisions](REQUIREMENTS.md) |
| What must each tool do? | [Feature contracts](FEATURES.md) |
| How do components interact? | [Architecture](ARCHITECTURE.md) and [interface](UI_DESIGN.md) |
| What can change the PC? | [Security and recovery](SECURITY.md) |
| How do we prove improvement? | [Benchmarks](PERFORMANCE.md) and [tests](TESTING.md) |
| How do we continue development? | [Contributor instructions](AGENTS.md) and [delivery plan](ROADMAP.md) |

## Developer build

Use Windows x64 with stable Rust MSVC, Visual Studio C++ build tools and a Windows SDK. From this directory run the following in PowerShell. Initial dependency resolution needs internet access.

    cargo test --all-targets
    cargo run --release

The app runs with your current permissions. Use a standard account. The High Performance switch makes a real temporary Windows power plan change after confirmation. Switching it off or closing the app attempts to restore the previous plan. An externally changed power plan is preserved. Closure of an application cannot be undone. The Settings page offers a recovery retry.

## Distribution

[Actions](https://github.com/crazyvenom/SaTz-Utility-Tool/actions) tests an unsigned per-user installer and portable package on a hosted Windows runner. A designated private test run created an unpublished draft for repository maintainers. See [private testing](PRIVATE_TEST.md). No public executable release is enabled. Update discovery checks GitHub for stable releases on launch. No automatic download or installation is enabled.

## What the controls do

- **Record session** stores a summary and up to 43,200 timed CPU, GPU and RAM samples locally. Export samples writes the latest nonempty session to a new CSV. Missing readings are blank. No audio, screen or game capture. Select Gaming to enter a renderer PID and capture 60 seconds using the optional [PresentMon console](https://github.com/GameTechDev/PresentMon) installed at Program Files/PresentMon/PresentMon.exe, or import a single-process PresentMon CSV for separate frame timing analysis. Timed captures use TimeInSeconds when available to show the five seconds containing the longest frame intervals with nearby load samples. Trace startup can offset alignment. MuMu host presentations may include repeated game frames.
- **Clean RAM** opens a memory review. **Trim SaTzCore** reduces this utility’s own working set on request. **Clean Junk** estimates eligible files. Review cleanup can stage selected top-level .tmp files older than seven days in your temp directory. Separate reviews cover .log files in that directory and .dmp files under LocalAppData/CrashDumps older than 30 days. Encrypted copies still occupy space. For space reclamation review Windows Disk Cleanup.
- **Boost My PC** reviews desktop apps you add by process ID on the Processes page. Rules apply to the executable path. Review the list before sending graceful window-close requests. **Protect PID** removes that path from future batches. No forced termination.
- **Multi-engine file** combines individual engine reports and signature information. Review every reported error. An unavailable or failed scan is inconclusive.
- **Virus Scan** requests a Defender custom scan without remediation. Existing Windows protection and cloud policies act independently. Confirm before scanning private material. Optional ClamAV requires ClamAV/clamscan.exe in Program Files with current definitions. YARA requires YARA/yara64.exe and trusted YARA/rules.yar there. Engines and definitions are not bundled. The VirusTotal button offers a browser lookup by file hash only.
- **Recovery log** lists local backup IDs. Restore item handles quarantine and Restore cleanup handles temporary files, old logs and crash dumps. Quarantine accepts eligible files directly in Desktop or Downloads. Each move requires approval and is limited to 64 MiB. Keep the original Windows account and recovery folder. Restoration preserves the file contents and sets an Internet warning on quarantine restores. Original timestamps, access rules and download metadata are outside the backup. Existing files cannot be overwritten.
- **Settings** cycles through profile, memory, sampling, privacy and recording options. Recording defaults to manual. Session mode follows manual Gaming Mode. Load spikes trigger short captures at high CPU or GPU usage. A low FPS event alone does not trigger recording. Exported settings exclude close rules, update exclusions and online lookup permission.
- **Software updates** lists WinGet candidates. Enter up to ten comma-separated package IDs and approve each separately. Exclusions apply to upgrades in SaTzCore. Installer actions can be irreversible. Repair Windows, Verify Windows and Restore point can request separate Windows elevation.
- **Local AI** requires an existing Ollama service on loopback port 11434 with llama3.2. Only the question you enter is sent. Do not include credentials.
- **Network test** requests permission for eight connections to 1.1.1.1 port 443. Packet test asks before sending ICMP requests. Compare DNS asks before contacting external resolvers. These timings describe public endpoints and cannot establish game latency.
- Save reports privately. They may contain paths, application names or event details.

## Building from source

Run the developer commands above. Then run packaging/build.ps1 with Inno Setup 6 available. Review tests in TESTING.md. Commit Cargo.lock after the first successful resolution and switch CI to locked builds before packaging.

## Repository

Clone the project with Git and enter the checkout before running the developer commands above.

    git clone https://github.com/crazyvenom/SaTz-Utility-Tool.git
    cd SaTz-Utility-Tool

[Build and browser checks](https://github.com/crazyvenom/SaTz-Utility-Tool/actions) run separately from public releases. Keep diagnostics outside Git.

[GPL-3.0-only](LICENSE). No paid tier or mandatory cloud account.

## Private testing features

- Gaming → Private trials describes a three-pair comparison using PresentMon CSV files. Trial results compares matching normal and Gaming Mode captures using median changes and ranges. It does not launch games or modify game clients.
- Each profile remembers recording, polling, boost, power, charts, shortcuts and memory preferences. Classic is the default dashboard. Settings → Quick actions switches to gaming diagnostics. Process protection and scan permissions stay separate.
- Processes → Memory growth samples six times over about ten seconds. It reports sustained increases of at least 16 MiB and does not close any software.
- Security → Startup files lists accessible, unambiguous local executable targets of startup entries. Use Scan startup with a listed number to inspect only that file. Scanner readiness checks provider files and Defender status. Stop task requests cancellation of the current scanner command. Time limits are 300 seconds per Defender or ClamAV command, 75 for YARA and 30 for signature inspection. Output above 8 KiB on either stream is marked incomplete. Local only skips Defender custom scans, certificate checks and browser hash lookups within manual file scanning. Windows protection operates independently. Local only is a scan preference, not a system-wide network control.
- Settings → Clear history removes a selected category after confirmation. Associated samples are deleted with session records. Backups and undo information are retained separately.


## Changes for the private PC test

- Save trial accepts a renderer PID and A1 through B3. It checks Gaming Mode state and will not overwrite an existing file. The selected trace folder is separate from session history. The comparison only keeps aggregate results in history.
- Offline advice uses measured CPU, GPU and RAM history, with explicit thresholds. Optional local Ollama remains separate. The launch test times five fixed Windows command runs. Driver candidates uses a Windows Update search after approval. Network rates shows interface totals. App traffic opens Windows Resource Monitor.
- Crash patterns groups recent application faults. App dependencies reviews current-user Store dependency links. Neither changes installed software.
- Settings → Privacy presets switches between local-only scanning with manual update checks and ask-first lookups with launch checks. Scanner exclusions apply to SHA-256 fingerprints during multi-engine reviews only. They do not change Defender, independent engine scans or Windows policy.
- Third-party ClamAV and YARA commands use Windows job limits after process creation. These constrain resource use and child processes. They do not provide a security sandbox. Keep the utility unelevated.


## Private.2

Hardware → PC test checks the Windows inventory, CPU, GPU, memory, active recovery records and optional tools. It tests a local database write inside a rolled-back transaction. Hardware → Overhead test samples this process for ten seconds. Gaming → Game readiness shows the active profile, frame budget and capture dependency. The optional NVIDIA charts show live temperature, clock and VRAM usage where available.

Boost approvals are now per profile. Protection always applies globally. Legacy review approvals are inactive until reviewed again. Reset app rule clears approvals for that executable across profiles before removing protection. Cleanup → Storage treemap visualizes the selected folder by logical size. The view groups small categories and keeps the detailed report below it. No file is removed by this tool.
