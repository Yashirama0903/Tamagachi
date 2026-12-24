# Codex Model & Intensity Guide: Desktop Tamagotchi Companion App

Use **GPT-6.3 Astra** for the architecture and low-level Windows 11 phases, and drop down to **GPT-6.2 Sol** for the heavier boilerplate and data-entry phases. Because your spec mixes tricky Win32/Direct2D internals with straightforward app logic, matching the model and reasoning effort to each phase will save quota without sacrificing reliability.

## Recommended Model & Intensity by Phase

| Phase / Task | Model | Reasoning Effort | Why |
| :--- | :--- | :--- | :--- |
| **Initial Architecture & Genome Schema** | **GPT-6.3 Astra** | **High** | Gets the Rust/Win32 crate choices, layered rendering pipeline, and server-ready genome boundary right before any code is written. |
| **Phase 1: Win32 Overlay Shell** | **GPT-6.3 Astra** | **High** | `WS_EX_LAYERED`, `DirectComposition`, per-pixel alpha, and dynamic click-through hit-testing are prone to subtle Windows 11 bugs at lower effort. |
| **Phase 2: Genome Engine & Renderer** | **GPT-6.3 Astra** | **Medium** | Deterministic allele resolution and palette-swapped layered sprites need clean math, but Medium is Astra's sweet spot for day-to-day engineering. |
| **Phase 3: Care, SQLite & Permadeath** | **GPT-6.2 Sol** | **Medium** | Standard state management, offline elapsed-time math, and SQLite persistence—fast and cheap on Sol. |
| **Phase 4: 100-Cue Behavior Engine** | **GPT-6.2 Sol** | **Medium** | Great for generating the 100-cue JSON/TOML manifest and wiring up the weighted state machine without burning Astra quota. |
| **Phase 5: Desktop Icon Parkour** | **GPT-6.3 Astra** | **High** | Reading `SysListView32` icon rects across Windows 11 DPI scaling and building the taskbar/window-edge fallback is the hardest part of this spec. |
| **Phase 6: Pomodoro Overlay** | **GPT-6.2 Sol** | **Medium** | Straightforward timer logic plus `WS_EX_TOPMOST \| WS_EX_NOACTIVATE` popup handling. |

*(Model capabilities and effort guidance based on OpenAI's current Codex lineup.)*

## Codex Mode Tips for This Spec

* **Use Persistent mode (GPT-6.3 Astra)** when you want Codex to autonomously implement a full phase, run `cargo check` / build, and fix Win32 compiler or borrow-checker errors on its own.
* **Skip `xHigh` / Max** for normal feature work—it adds latency and eats quota fast. Only bump up to `xHigh` if you hit a stubborn Direct2D flicker, focus-stealing bug, or CPU spike that High can't solve.
* **Use Ultra mode** only if you split independent workstreams in parallel (for example, building the SQLite care layer and the 100-cue manifest at the same time).

## Simple Default Strategy
If you'd rather not switch models mid-project, stick with **GPT-6.3 Astra on Medium** as your default and only bump to **High** for the architecture prompt, Phase 1, and Phase 5.
