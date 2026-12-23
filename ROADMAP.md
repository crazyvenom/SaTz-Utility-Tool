# Delivery status

Development builds are GitHub Actions test artifacts. No public 1.0 release has been made. The task list below distinguishes the Windows implementation from the target described by FEATURES.md.

| Decisions | In this working tree | Still required before 1.0 |
|---|---|---|
| 1–17 | Manual Windows x64 utility. Reference system and game settings documented. | Measure on the target Windows 10 machine and record exact OS, display, game and driver versions. |
| 18–20, 64 | Optional working set trim for SaTzCore itself, CPU, disk delta and RAM tables, memory review, PID inspection and persistent per-path protection and confirmed batch close requests for supported desktop apps. | Pressure history, configurable boost plans, threshold modes, GPU and network attribution. |
| 21–24, 62 | Combined single-file report, manual Defender custom scan, optional local ClamAV and YARA adapters, SHA-256, hash-only browser lookup after confirmation, signature and threat reports. | Restricted workers, safe archive budgets, privacy profiles, controlled quarantine and restoration, process and startup scan coverage. |
| 25–27, 30, 32, 35, 60 | Old temp file estimate, largest files, candidate duplicates, volume and device reports, installed apps, startup and services, handoff to Windows management tools. | Approved in-app cleanup, package upgrades, driver backup, leftover analysis, startup undo, debloat plans, treemap. |
| 28–29, 51, 53, 55–59 | Manual High Performance power mode with journal and recovery. Manual system load recording. Optional timed PresentMon capture and separate 400 and 120 FPS CSV analyses. CPU and RAM microbenchmarks. No launcher, overlay or auto activation. | Verify PresentMon on both games, profile-specific resource rules, recording modes, storage and GPU benchmarks, regression detection and paired trials. |
| 31, 33, 36, 54 | TCP probe, network and error reports, privacy, gaming, power and repair entry points. | Per-app traffic, packet diagnostics, guided repairs, individual adjustments with verification and undo. |
| 34, 37–39, 63, 67–69 | Native Slint concept C dashboard, live system counters, optional NVIDIA sensors, basic hardware inventory and reduced minimized sampling. | Validate screenshot at multiple DPI levels, keyboard navigation, adjustable charts, additional sensors and performance budgets. |
| 40–48 | GPL source, per-user installer, portable variant, SQLite, update discovery, Windows CI and smoke tests. | Sign and verify updates, lock dependencies, finish privilege separation before enabling release elevation, verify package licenses. |
| 49–50 | Manual prompt to a local Ollama instance. | Optional built-in model, evidence-based recommendations and local baseline learning. |
| 52, 61, 65–66, 70 | Power plan recovery, in-app status, retention import/export and project blueprint. | Central undo for other actions, launch reminders and full profile portability. |

Do not advance to a release until each row has reproducible evidence. Do not label desktop launch tests as measurements of gameplay, threat coverage or speed improvements.
