# SaTzCore · SaTz-Utility-Tool

Utility tool for Windows

A personal Windows gaming and maintenance utility. The first public release target is **1.0.0**. This tree is a development snapshot with no installer or public binary.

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

The development build only reads counters. It runs without elevation. The final Windows manifest and administrative safeguards are pending. The workflow builds and tests without publishing binaries. Commit Cargo.lock after the first successful resolution and switch CI to locked builds before packaging.

## Repository

Clone the project with Git and enter the checkout before running the developer commands above.

    git clone https://github.com/crazyvenom/SaTz-Utility-Tool.git
    cd SaTz-Utility-Tool

[Build and browser checks](https://github.com/crazyvenom/SaTz-Utility-Tool/actions) run separately from public releases. Keep diagnostics outside Git.

[GPL-3.0-only](LICENSE). No paid tier or mandatory cloud account.
