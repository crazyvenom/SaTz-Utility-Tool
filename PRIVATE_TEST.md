# SaTzCore · Private Windows test

This unsigned x64 build is for private evaluation before release. It is incomplete. Keep the draft unpublished and keep personal files and test results out of GitHub.

## First launch

1. Download **SaTzCore.exe** and **SHA256.txt** from the same draft into Downloads. In PowerShell run the following and compare the hash to the SaTzCore.exe line. Stop on a mismatch or a security alert. Leave Windows security protections enabled.

       Get-FileHash "$HOME\Downloads\SaTzCore.exe" -Algorithm SHA256

2. Run SaTzCore.exe as a standard user. No installer or credentials are needed. Settings and recovery use the SaTzCore folder under LocalAppData. The optional installer adds shortcuts. The optional portable ZIP needs full extraction and portable.flag beside the executable. Use only one version at a time.
3. Open Hardware → PC test. Confirm the Windows build, CPU, GPU, memory and desktop refresh rate. Check for a successful database test. If local history or recovery is unavailable, skip any changes. Return to the Classic dashboard. Verify CPU, RAM and any available GPU readings. Use Settings → Privacy presets to switch off launch update checks and select local-only scans. The default launch checks GitHub for releases.
4. Record for 30 seconds, stop, then open Gaming → Export samples and save to a new file. Verify CPU and RAM change. Unavailable sensors remain blank. Check Offline advice in Tools. Close and reopen. Confirm the history remains.
5. Record the active plan in Gaming → Power plans. Toggle Gaming Mode and review the consent prompt. Turn it off and verify the original plan. Repeat with normal exit while active. If the plan is wrong, stop testing and inspect Settings → Recovery and Windows Power Options.

## Button help

Pause over a button for 0.4 seconds. Check the sidebar, Boost My PC and a few buttons after scrolling. Move away to dismiss the tip. Hovering alone should never start a tool.

## Dashboard alignment in private.4

Close the previous version completely before starting this build. Maximize the window. Check that the wordmark stays at the top left, all eight tabs stay in the left column, and the selected profile sits beside the artwork. Confirm both lines of Boost My PC remain visible. Restore the window and resize again. The supplied Dashboard-example.png is a native Windows render with sample data.

## Additional checks

- Hardware → Overhead test samples the utility for ten seconds. Repeat with the window minimized. The results are a short observation, not the full release performance test.
- Settings → Show charts cycles from the default system graphs to NVIDIA sensors and then hidden plots. Unsupported NVIDIA hardware falls back to system readings.
- Processes → Profile apps shows approved review entries for the current profile and protected paths for all profiles. Older shared approvals require adding an application again. Reset app rule removes protection and all profile approvals for the selected PID after confirmation. Closing a window is irreversible.
- Cleanup → Storage treemap reads a selected local folder without removing anything. Test on a small folder. Stop task cancels the inventory.

## Game comparison

Select the matching profile in Gaming and open Game readiness. Separate Valorant and MuMu into different private folders. Keep the same map, graphics settings, monitor refresh, drivers and game version in each comparison. Warm up first. Do not change game files or anti-cheat settings.

Save trial requires a compatible PresentMon console at Program Files/PresentMon/PresentMon.exe with permission to read presentation events. It is optional and not bundled. Enter the renderer process ID from Processes followed by a space and a trial label such as 1234 A1. Use A1, B1, B2, A2, A3, B3 in that order. Switch Gaming Mode off for A and on for B. Return to the game after confirmation. Use the same folder for all six captures. Switch Gaming Mode off and choose Trial results to compare them. You may also supply six compatible external CSVs.

The goals are 400 FPS in Valorant and 120 FPS in MuMu. Check 1% lows and p99 frame time alongside averages. Host presentation rates can include repeated emulator frames. Report unmatched hot drops as observations. Leave testing if the game blocks recording. Do not bypass a warning.

## Safety and feedback

Start with harmless test files. Skip maintenance or repairs on valuable data. The app can request window closure, change power settings, invoke installers, request UAC for repairs and move files into encrypted recovery. Staging is not disk space reclamation. Keep the recovery directory and Windows profile intact. Windows Security acts independently. ClamAV, YARA rules, PresentMon and Ollama are optional external dependencies. Missing engines and timeouts are inconclusive.

For feedback, share only the Windows build, graphics driver version, profile, exact action, error text and aggregate performance comparisons after removing personal information. Do not share raw traces, quarantined files, local databases or account details.
