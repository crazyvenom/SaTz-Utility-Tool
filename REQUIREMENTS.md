# Product decisions

Each row records one interview answer. Later specific preferences override broad earlier selections. Targets describe desired results. They carry no performance guarantee.

| ID | Decision |
|---|---|
| 01 | Personal use. No registration, subscriptions or advertising. |
| 02 | Windows 10 target. Confirm edition and build on test machine. |
| 03 | Custom gaming desktop. |
| 04 | Ryzen 5 5600. |
| 05 | RTX 3060 with 12 GB VRAM. |
| 06 | 32 GB DDR4, four 8 GB modules at 3200 MT/s. |
| 07 | Two M.2 SSDs, Gen 3 and Gen 4, plus 2 TB HDD. Discover volume mapping at runtime. |
| 08 | Prioritize Valorant frame consistency and BGMI hot drops. |
| 09 | Valorant reported 300–350 FPS. Aim for sustained 400+. |
| 10 | Current 240 Hz display, planned upgrade to 400 Hz. |
| 11 | Preserve Valorant 1568 × 1080. |
| 12 | BGMI reaches 120 FPS with drops in busy landings. Target sustained 120. |
| 13 | MuMu running Android 15. Emulator build unknown. |
| 14 | Baseline 8 virtual cores and 12 GB. |
| 15 | Vulkan. |
| 16 | Emulator resolution 1280 × 960. |
| 17 | Launch manually. No boot entry, resident service or monitoring after exit. |
| 18 | Configurable Boost My PC with approved low-risk actions and separate advanced approvals. |
| 19 | Classify processes, explain usage and honor close and protection lists. |
| 20 | Manual, threshold, pressure and boost memory modes. Avoid disruptive clearing during play. |
| 21 | Combined local engines and optional reputation and process analysis. |
| 22 | Ask before every threat action. No automatic quarantine or deletion by this app. |
| 23 | Configurable online privacy. Hash lookup during manual scans when configured. Explicit consent per file upload. |
| 24 | Manual scans only. No automatic download, USB or background scanning. |
| 25 | Selectable cleanup categories with estimates and measured results. |
| 26 | Advanced uninstall, bulk review, remnants and recovery. |
| 27 | Drivers from trusted sources with backup and supported rollback. |
| 28 | Custom gaming profiles, restoration and performance diagnostics. |
| 29 | Record frame times, lows, bottlenecks, history and recommendations. |
| 30 | Startup impact, services, scheduled tasks and undo with approval. |
| 31 | Network diagnostics, per-app usage and configurable gaming network profiles. |
| 32 | Drive-aware maintenance, health and reports. |
| 33 | Guided Windows repairs, crash diagnosis and recovery. |
| 34 | Configurable live hardware graphs including supported temperatures, utilization and clocks. |
| 35 | Software updates, exclusions, history and approved bulk installation. |
| 36 | Configurable privacy profiles protecting credentials, sessions and bookmarks. |
| 37 | Premium dark hybrid interface, blue and cyan, optional reduced animations. |
| 38 | Customizable hybrid dashboard with graphs and quick actions. |
| 39 | No floating desktop widget. |
| 40 | Portable and installed Windows EXEs. |
| 41 | Release app requests administrator privileges at launch through UAC. |
| 42 | Check for app updates on launch. Ask before download and installation. |
| 43 | Local SQLite, portable nonsecret data, JSON import and export, protected keys. |
| 44 | SaTzCore. |
| 45 | Public repository with private runtime data. |
| 46 | GPL v3. Use GPL-3.0-only for this source tree. |
| 47 | Integrated development and internal testing, one public release. |
| 48 | Rust, Windows interfaces, Slint subject to validation. |
| 49 | Explainable rules, baseline learning and optional offline AI. |
| 50 | On-demand local model and optional existing local provider. Unload owned models during games. |
| 51 | Full benchmark suite with comparable runs and regression reporting. |
| 52 | Central recovery, supported snapshots, undo and restore points. |
| 53 | Maximum Gaming as the priority. Keep system and game safeguards. |
| 54 | Individual Windows tweaks with impact, restart needs and undo. |
| 55 | No launcher. |
| 56 | Manual gaming activation and deactivation only. No automatic detection. |
| 57 | No overlay. |
| 58 | Automatic restoration on application exit. Keep approved permanent changes. |
| 59 | Manual, off, session and spike-triggered performance recording. Manual default. |
| 60 | Reviewable debloat with component protection and recovery. |
| 61 | Maintenance reminders only when opened. No scheduler. |
| 62 | Read-only file inspection, duplicates, treemap and optional manual scan. |
| 63 | Basic system information only. Detailed live sensors stay in Hardware. |
| 64 | Per-app closure rules. Try graceful close first. Require explicit force-close authorization. |
| 65 | In-app notices only. No Windows toasts. |
| 66 | Configurable retention per data category, expiration on launch. |
| 67 | Adaptive sampling, idle rendering limits and self-monitoring. |
| 68 | Speed S symbol. |
| 69 | Approved concept C, Maximum Gaming Dashboard. |
| 70 | Blueprint, architecture and instructions first, then implementation. |

## Boundaries

Use detected hardware in the running app. The configuration above is a benchmark fixture. The owner did not specify a motherboard, Windows build, ISP, exact MuMu build or Windows drive. Do not guess. A public source tree does not authorize publishing personal reports. All Q01–Q70 choices are requirements or context, not implementation claims.
