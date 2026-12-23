# Feature contracts for 1.0

These are delivery criteria. See [status](ROADMAP.md) for what exists. Every collection or long operation needs cancellation, progress, a partial-result state and understandable failure reasons.

## Performance and sessions

| Tool | Behavior and acceptance rule |
|---|---|
| Boost My PC | Show a proposed diff, separate approved low-risk operations from pending ones, record actual savings and offer undo for reversible changes. No automatic malware response. |
| Process manager | Show publisher, path, signature, CPU, private memory, disk, network and supported GPU counters. Group protected, user-protected, optional, approved and unverified entries. Detect restarts. A protection rule wins every conflict. Recheck identity before acting. |
| Memory | Show physical, available, cached and committed memory, trends and sustained growth. Exclude games. Allow pressure-based, manual, threshold and Boost modes. A high usage percentage alone triggers review. Measure effects before repeating. |
| Gaming | Select Valorant, MuMu or custom settings manually. Pause approved sync and adjust supported power options. Provide graceful app closure as a separate irreversible choice. Restore settings on deactivation or exit. |
| Diagnostics | Capture supported presentation times, CPU cores, clocks, memory, disk, thermals, network and competing work. Correlate spikes with timestamps. Distinguish host presentation, emulated frames and latency. |
| Hardware | Live polling and min/mean/max charts for available CPU, GPU, VRAM, RAM, drives, motherboard, cooling, power, network and temperatures. Basic inventory only. Never invent unsupported readings. |
| Benchmarks | CPU single/multi, GPU, memory, disk, launch, boot, network and game runs. Report limits, variance, matching baseline and regressions. Ask before write-intensive tests. |
| Network | Ping, jitter, loss, DNS comparison and per-app transfer rates. Review active downloads. Confirm adapter changes and restore previous values. |
| Intelligence | Explain observations locally first. Keep hypothesis, evidence, uncertainty and suggested experiment separate. Optional model download or opt-in local provider. No execution authority. |

## Security and maintenance

| Tool | Behavior and acceptance rule |
|---|---|
| Manual scanner | Accept drag/drop, Explorer action, files, folders, drives, archives, processes and startup entries. Limit recursion, bytes and time. Preserve engine results separately. Report skipped, encrypted, offline and stale inputs. |
| Threat review | Show file hash, publisher, detection names and evidence for suspected miners, keyloggers, ransomware, spyware, trojans, adware or unwanted programs. Prompt for quarantine, restore, ignore, rescan, app-only exclusion or deletion. |
| File analyzer | Inspect metadata, ownership, locks, association and Authenticode. Visualize folder size. Group same-size candidates by SHA-256 and confirm byte equality before duplicate removal. Skip links and distinguish hard links. |
| Cleanup | Estimate eligible temporary files. Review browser data, update leftovers, dumps, recycle bin and remnants. Protect downloads, personal files, shader caches, cookies and credentials by default. Revalidate each candidate. |
| Storage | Discover physical device type and volume mapping. Use supported Windows media-aware optimization. Report SMART, wear and temperature if available. Skip ambiguous devices. |
| Uninstall and debloat | Use registered removal methods after publisher and dependency checks. Support bulk, Store, broken installs and extensions. Preview residual paths separately. Preserve security, shared runtime, hardware and gaming dependencies. |
| Startup | List boot impact, delayed launch, registered entries, tasks and services. Flag orphans and unknown publishers for inspection. Confirm changes individually. |
| Driver manager | Inventory devices. Offer signed official updates, release notes, ignore list, supported backup and rollback. No automatic firmware or BIOS updates. |
| Software manager | Compare installed versions to trusted sources. Review selected stable package updates, preserve exclusions, record outcomes and disclose unavailable rollback. |
| Windows repair | Inspect events, crash summaries, runtimes, DirectX, system files, updates and networking. Separate diagnostics from approved SFC or DISM repairs. Show exit status and reboot requirements. |
| Tweaks | Explain visual effects, game settings, recording, indexing, input, USB power, scheduling and power controls. Diagnose latency and core parking. Show measured impact and undo. |
| Privacy | Individual consent for browser and activity history, clipboard, app permissions, location and supported advertising settings. Keep credentials and sessions by default. |
| Recovery | Timeline of applied changes, previous values and failed reversions. Support per-item undo and restore points where available. Stop high-risk changes if backups fail. |
| Settings | Local profiles, storage use, non-secret JSON transfer, retention, manual deletion, app update notices and launch-only reminders. No telemetry. |
