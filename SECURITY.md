# Safety and privacy requirements

## Elevation and trust

The release requests elevation at launch. Keep the current diagnostic prototype unprivileged. Before enabling elevation isolate untrusted file parsing, model inference and network content in restricted workers. Treat local files, filenames, IPC requests, paths, preferences and AI output as untrusted. Validate every operation against a typed allowlist in the privileged component. Never execute shell strings from UI text or downloaded content. Bind authorized actions to a session, target and expiry. Resolve executables from trusted locations only.

- Protect OS components, security tools, game integrity services, active games, critical processes and user exclusions. Deny on uncertain identity. Verify PID plus creation time and executable identity again at approval. Prefer graceful closure. Skip on timeout unless explicitly authorized. No code injection, client modification or monitoring hooks inside games.
- Open targets without following reparse points. Verify final file identity before mutation. Reject protected roots, unexpected links and changes since preview. Treat deletion and force-close as irreversible. Record rollback limits first.
- Verify app update signatures against a pinned release key before installation. Require user action for download and install. Reject unsigned, modified or downgraded packages. Restrict CI to read-only permissions during development.

## Manual scan policy

Default to local checks when no reputation key is configured. Explain that a hash can identify a file. Offer offline, ask-first, hash-only and explicit upload modes. When configured for automatic lookup, send only SHA-256 during user-started scans. Never upload unknown files automatically. Explain third-party sharing before individual approval. Cache results with dates, respect provider terms and quotas and stop on throttling. Do not bundle keys.

A scan must show whether each engine actually ran. If no engine completed, report inconclusive. Never infer safety from a missing report, an unsigned binary or low CPU use. App actions need permission. Use report-only engine integrations. Where a provider can remediate or submit samples independently, disclose the behavior before invocation and skip that provider when it cannot satisfy the chosen mode. Never change Windows protection settings to accommodate a scan.

Store quarantined items outside the project in a restricted, non-executable container with original identity and integrity metadata. Require confirmation for restoration, destination conflict and permanent deletion. Exclusions affect SaTzCore only. Do not retain raw samples in logs or Git.

## Distribution review

Review dependency licenses and redistributable assets before bundling Slint, scanner engines, models, signatures or telemetry libraries. Keep unavailable integrations disabled with a clear reason. Never publish user paths, API material, scan content, serial numbers, production logs or private reports.
