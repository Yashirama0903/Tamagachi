# Phase 1 · Windows overlay

Pip is a single WS_POPUP window. WS_EX_LAYERED lets Windows route mouse input through fully transparent pixels. WS_EX_NOACTIVATE preserves typing focus during normal use. The pet is topmost and excluded from Alt+Tab. The native context menu requests foreground only when opened explicitly.

## Rendering and input

The Rust sprite module builds a 48 × 48 pixel frame from separate tail, body, face and expression layers. The renderer scales by nearest neighbour into a small top-down DIB and sends it to UpdateLayeredWindow. This first build needs no Direct2D device or external image decoder. Movement repositions the existing surface. Monitors use per-monitor V2 DPI awareness.

The message loop blocks between events. Idle blinks occur about every 4.2 seconds. While a full-screen app covers the monitor, blinking stops and the monitor check runs every 10 seconds. Pausing or hiding stops the animation timer. Only dragging uses a 16 ms input timer, which ends on release, cancellation or loss of cursor access. This avoids requiring keyboard focus to drag.

A second launch restores the pet. The tray registration retries if the shell restarts or refuses the icon. The menu prevents hiding while the icon is unavailable. The app does not change notification area preferences.

## Verification on Windows 11 x64

Tested with Rust 1.100.1, x86_64-pc-windows-gnu. The packaged executable is 401,408 bytes. Run desktop checks individually, with no other copy running.

```powershell
cargo test --locked --all-targets
cargo test --locked live_overlay -- --ignored --nocapture
cargo test --locked desktop_tray -- --ignored --nocapture
.\scripts\Measure-Idle.ps1 -Seconds 60
```

- The ABI layout, sprite masks, clamp and size tests passed. The live overlay test passed foreground preservation, native face and corner hit tests, drag logic, click reaction, pause, reset, size changes, unavailable-tray fallback and shutdown.
- The restricted test process received Windows error 5 (access denied) when calling Shell_NotifyIconW. The separate tray test failed in that environment. On an interactive desktop, check the hidden icons area, toggle visibility and test the menu. The optional check_tray example asks Windows for the running pet's tray rectangle.
- Mixed-DPI hardware, exclusive full-screen games and Explorer restart still need manual coverage.

## Idle baseline

With the release build at regular size and motion enabled, the measurement script waited three seconds, then sampled once per second for 60.44 seconds in the restricted test desktop. Working set averaged **14.14 MiB**, reached **14.17 MiB** and private memory ended at **1.96 MiB**. Windows reported zero additional process CPU milliseconds at the counter's resolution. That is below the idle target for this sample. Load can vary with desktop environment, scaling and interaction. The shell registration retry was active during the sample.
