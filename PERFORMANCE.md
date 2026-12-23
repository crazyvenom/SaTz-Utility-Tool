# Benchmark protocol

Gaming goals are hypotheses. A frame budget of 2.50 ms corresponds to 400 FPS and 8.33 ms to 120 FPS. Show the proportion of frames exceeding each target. Separate an average from sustained performance.

1. Record exact Windows build, driver, game or emulator version, display refresh, resolution, caps, power settings and measuring tool. Use the fixture in REQUIREMENTS.md. Keep 240 Hz and 400 Hz trials separate.
2. Warm up for five minutes. Alternate baseline and optimized conditions over at least three pairs. Use matched Valorant practice routes and equal capture durations. For BGMI record comparable landing areas and mark the hot-drop interval manually. Label unmatched live matches as observational.
3. Keep the recorder configuration fixed. Compare its overhead in a separate run. Use a monotonic clock. Reject zero, reversed or discontinuous intervals. Mark dropped events. Host presents may include repeated emulator frames. Report their source and never equate them with guest FPS without verification.
4. For N frame intervals use 1000 × N / sum(interval ms). Define 1% and 0.1% lows as 1000 divided by the mean of the slowest ceil(N × fraction) intervals. Hide 0.1% low below 1,000 intervals. Report p99 frame time, median of paired changes and range. Mark captures with missing events incomplete.
5. Compare one change at a time. Correlate spikes with core load, GPU busy time, clock changes, IO and network delay. Report plausible causes and a repeatable test. Suggest reverting settings that consistently worsen lows.

## Application budget

Provisional targets for release builds on the reference desktop. Measure after warmup for ten minutes and record the whole process tree. Separate model inference, benchmarks, scanning and detailed recording.

| Measure | Dashboard | Gaming minimized |
|---|---|---|
| Average total CPU | under 2% | under 0.5% |
| Private working set | under 100 MB | under 30 MB |
| GPU | under 2% | near idle |
| General sensors | 1 s | 5 s |
| Chart drawing | Only on changes | Suspended |

Also test idle core under 50 MB, launch to usable UI under two seconds, zero remaining workers on exit and no unsolicited network activity during gameplay. Publish measured values with the build ID.
