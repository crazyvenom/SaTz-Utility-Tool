# SaTzCore contributor instructions

Read REQUIREMENTS.md and ROADMAP.md first. Check the approved concept C before changing UI. Document any change in scope. Keep the original fixture separate from runtime measurements.

1. Start with a failing test or reproducible case. Update readiness in ROADMAP.md after verifying behavior.
2. Keep effects behind typed Windows adapters. Enforce SECURITY.md both at plan creation and immediately before execution.
3. Preserve manual startup, game control, in-app notices and manual-only scanning. Ensure exit restores temporary settings. Keep unavailable features visibly unavailable.
4. No automatic driver installs, process injection, anti-cheat interference, unapproved uploads or irreversible cleanup. Avoid blanket process termination and memory purges.
5. Run tests in TESTING.md. Distinguish source review, VM results and measurements on actual hardware. No generated chart is evidence of measured performance.
6. Never commit credentials, runtime databases, personal records, private logs, game binaries or malware samples. Review staged files. No public intermediate binary releases.
7. Record dependency versions, licensing, skipped checks and concrete blockers. Do not introduce paid dependencies or mandatory accounts.
