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

## Try a development build

Open the successful Windows run under [Actions](https://github.com/crazyvenom/SaTz-Utility-Tool/actions) and download the SaTzCore-Windows-x64 artifact while signed into GitHub. Extract the full ZIP. Use one option.

- For portable use, keep the portable folder intact, including portable.flag. Run SaTzCore-Portable.exe in a writable location.
- For a per-user installation, run SaTzCore-Setup.exe. The installer adds Start menu and desktop shortcuts.

The build is unsigned. Verify its source and the artifact before running. No paid API or sign-in is required by the desktop utility. Opening the app checks this repository for stable release tags. It never downloads or launches an update automatically.

## What the controls do

- **Record session** records CPU, GPU where available and peak RAM in a local summary. No audio, screen or game capture. Select Gaming to enter a renderer PID and capture 60 seconds using the optional [PresentMon console](https://github.com/GameTechDev/PresentMon) installed at Program Files/PresentMon/PresentMon.exe, or import a single-process PresentMon CSV for separate frame timing analysis.
- **Clean RAM** opens a memory review. **Trim SaTzCore** reduces this utility’s own working set on request. **Clean Junk** estimates eligible files. Windows Disk Cleanup handles the removal prompt.
- **Boost My PC** reviews desktop apps you add by process ID on the Processes page. Rules apply to the executable path. Review the list before sending graceful window-close requests. **Protect PID** removes that path from future batches. No forced termination.
- **Multi-engine file** combines individual engine reports and signature information. Review every reported error. An unavailable or failed scan is inconclusive.
- **Virus Scan** requests a Defender custom scan without remediation. Existing Windows protection and cloud policies act independently. Confirm before scanning private material. Optional ClamAV requires ClamAV/clamscan.exe in Program Files with current definitions. YARA requires YARA/yara64.exe and trusted YARA/rules.yar there. Engines and definitions are not bundled. The VirusTotal button offers a browser lookup by file hash only.
- **Local AI** requires an existing Ollama service on loopback port 11434 with llama3.2. Only the question you enter is sent. Do not include credentials.
- **Network test** requests permission for eight connections to 1.1.1.1 port 443. Connection timings are distinct from game latency.
- Save reports privately. They may contain paths, application names or event details.

## Building from source

Run the developer commands above. Then run packaging/build.ps1 with Inno Setup 6 available. Review tests in TESTING.md. Commit Cargo.lock after the first successful resolution and switch CI to locked builds before packaging.

## Repository

Clone the project with Git and enter the checkout before running the developer commands above.

    git clone https://github.com/crazyvenom/SaTz-Utility-Tool.git
    cd SaTz-Utility-Tool

[Build and browser checks](https://github.com/crazyvenom/SaTz-Utility-Tool/actions) run separately from public releases. Keep diagnostics outside Git.

[GPL-3.0-only](LICENSE). No paid tier or mandatory cloud account.
