# Cloud Tamagotchi Project

This branch carries Windows 11 x64 development builds. Pet profiles, nicknames, routines and desktop placements stay on the computer. Only project files go to GitHub.

## Get a preview

Open [the branch checks](https://github.com/Yashirama0903/Tamagachi/actions/workflows/windows.yml?query=branch%3Acloud-tamagotchi-project). Pick a successful run and download its Windows x64 artifact within 14 days. Exit Tamagachi before switching builds. With the app closed, copy the entire `%LOCALAPPDATA%\Tamagachi` folder somewhere safe before trying a preview. Extract the ZIP to a fresh folder and open the unsigned executable.

## Try parkour

Place the pet near an icon with free space above it. Right-click **Jump now**. The pet should land above the icon and spread its paws. If the icon is out of range or the path is obstructed, the pet can try a short jump in open space. On a screen without icons, try jumping just above the taskbar. Reaching for the pet interrupts the jump. **Stay in place**, **Pause motion**, fetch and active timers disable the command.

## Verification

The [first full Windows desktop run with parkour](https://github.com/Yashirama0903/Tamagachi/actions/runs/52672373412) passed the standard tests, overlay interactions, sample-icon jump, Explorer scan and packaging. Explorer returned positions for five out of six items. The app kept all five valid positions. An entirely failed scan still uses conservative fallback geometry on startup.

The extracted GNU build of the same source launched twice under Wine with a disposable copy of a v0.9.0 demo profile. The **Jump now** menu shortcut moved the pet 96 pixels horizontally. Both launches exited normally. SQLite reported a clean integrity check and the profile, care, names and habits matched the original. Wine lacks Explorer's icon host, so icon verification uses the native Windows runner.

The workflow runs the desktop tests separately to isolate windows, timers and temporary databases. The six-pet measurement includes animation and desktop polling. It measures a busy session. Use `scripts/Measure-Idle.ps1` on a local Windows desktop for idle measurements.
