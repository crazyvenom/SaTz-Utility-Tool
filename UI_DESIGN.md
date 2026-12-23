# Maximum Gaming dashboard

[Approved concept C](assets/dashboard.png) sets the visual target. Its example data, window controls and concept label are illustrative. Use the artwork for branding, real widgets for all interaction and real readings in production. Remove the concept label from the final application.

At 1586 × 992 the header occupies 70 px and left navigation 240 px. The main column starts at x=265. Align the gaming header, metric strip and actions to this rail. Put the blue glass Speed S on the right of the profile. Keep text legible against dark navy. Use cyan #12E8F3 for active outlines, blue #1188FF for selection, #F2F7FC for primary text and #A9BBCD for secondary labels. Use system sans with bold headings. Keep the hero static.

| Region | Behavior |
|---|---|
| Header | Speed S wordmark, standard Windows controls. Close triggers restoration. |
| Rail | Dashboard, Gaming, Processes, Security, Cleanup, Hardware, Tools, Settings. |
| Profile | Maximum Gaming selected, switch initially off. Selecting a profile never activates it. Record session remains independent. |
| Metrics | CPU, GPU and memory with device labels, sparkline and unit. Unknown readings show unavailable. |
| Quick actions | Clean RAM previews eligible actions. Virus Scan opens a picker. Clean Junk opens an estimate. Circular Boost My PC opens the configured plan. |
| Notices | Inline progress, reasons, errors, retry and recovery. No overlay, widget or desktop alerts. |

Use logical pixels and keyboard focus order through navigation, profile, metrics, then actions. Support Enter, Space and visible focus. Give icon-only controls accessible names. At narrow widths collapse the rail and wrap actions before shrinking text. Test 100%, 125%, 150% and 200% scaling. Pair colors with text. Minimized views stop chart drawing.
