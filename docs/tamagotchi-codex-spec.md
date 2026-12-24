# Project: Desktop Tamagotchi Companion App (Windows 11)

## Overview
Build an ultra-lightweight, Tamagotchi-style desktop companion app for **Windows 11**: a unique, genetically randomized digital avatar that lives directly on the user's desktop, reacts to care and play, does parkour across desktop file icons, acts as an always-on-top Pomodoro break reminder, and features true **permadeath**.

The local MVP must also include a clean, deterministic **gene/trait system** architected so a server-authoritative **paid breeding mechanic** can be added later without rewriting the client.

## Target Platform & Technical Direction
- **Primary OS:** Windows 11 (64-bit)
- **Visual Style:** [e.g., 2D pixel art / modular vector / chibi sprite] using **layered/modular parts + palette swaps** so randomized visual traits compose cleanly across all animations.
- **Tech Stack Preference:** Prioritize minimal CPU/RAM overhead on Windows 11 (e.g., **Rust + Win32/Direct2D** or **C++ / C# NativeAOT**). Avoid heavy runtimes like Electron or Chromium-based shells.

---

## Core Requirements

### 1. Ultra-Low Resource Usage (Strict Constraint)
- Borderless, transparent Windows 11 overlay window with per-pixel alpha and click-through everywhere except the avatar and active UI popups (`WS_EX_LAYERED` / `DirectComposition` + dynamic hit-testing).
- Minimal background footprint (target < 1–2% CPU when idle, minimal RAM, no constant 60 FPS redraws when static).
- Event-driven updates, sprite-sheet/modular layered rendering, and adaptive FPS throttling (throttle down when idle or when a fullscreen app/game is running).
- Lightweight local persistence (SQLite) with infrequent batched writes.

### 2. Care, Feeding, Relationship & Permadeath
- Track persistent stats across real elapsed time (including offline time between sessions): **Hunger**, **Health**, **Mood/Happiness**, **Energy**, and **Bond/Relationship Level**.
- **Feeding:**
  - **Food:** Restores hunger and maintains health to keep the avatar alive.
  - **Snacks:** Smaller hunger restore, stronger mood/bond boost, and special reactions (affected by the avatar's genetic preferences).
- **Permadeath (Strict):**
  - Prolonged neglect (e.g., Hunger/Health hitting zero past a clear critical warning state) causes **permanent death**.
  - Dead avatars cannot be revived locally; they are archived into a read-only **Memorial / Graveyard log** (recording name, traits, lifespan, bond reached, cause of death, and genome summary).
  - After permadeath, the user must hatch/adopt a brand-new avatar with newly randomized genes.
  - Include clear visual/behavioral distress warnings before death so it feels tense and fair rather than sudden.

### 3. Play & Windows 11 Desktop Parkour
- **Mouse Petting:** Rubbing/hovering the cursor over the avatar detects petting gestures and triggers affectionate reactions, mood gain, and bond growth.
- **Desktop Icon Parkour:**
  - Read the bounding boxes of files/icons sitting on the Windows 11 desktop (using native Win32 desktop `SysListView32` / Shell view icon rect inspection) so the avatar can jump between icons, climb them, sit/perch on top of them, peek behind them, or slip off them.
  - Include a graceful fallback to screen edges, taskbar, and active window titlebars if desktop icons are hidden or unavailable.

### 4. Pomodoro Focus & Break Reminder
- Built-in configurable Pomodoro timer (default 25 min focus / 5 min break, customizable).
- During focus sessions, the avatar enters a quiet, unobtrusive focus posture.
- When a focus session finishes, the avatar **pops up above whatever app, game window, or browser tab is currently active** (`WS_EX_TOPMOST | WS_EX_NOACTIVATE` so it doesn't aggressively steal typing focus) with an animation, speech bubble reminding the user to take a break, and quick actions (Start Break / Snooze / Dismiss).

### 5. 100 Unique Animations & Behavioral Cues
- Build a **data-driven behavior & animation engine** (state machine + weighted behavior scheduler) supporting **100 distinct animations/behavioral cues** expressing emotion, health, personality, and context.
- Store all 100 cues in a structured manifest/registry (JSON/TOML) across clear categories:
  1. **Idle & Ambient Quirks (20):** yawning, stretching, humming, napping, daydreaming, cursor-watching, sneezing, chasing dust, etc.
  2. **Emotional & Critical States (20):** joyful, excited, proud, sleepy, bored, lonely, sad, grumpy, startled, shy, sick, starving warning, etc.
  3. **Feeding & Cravings (15):** tummy rumble, begging, munching food, ecstatic snack reaction, picky refusal, favorite-snack celebration, full/satisfied, etc.
  4. **Play & Petting (15):** leaning into cursor, blushing, zoomies, playful bounce, ticklish giggle, rolling over, etc.
  5. **Desktop Parkour (15):** running jump, ledge grab, icon climb, dangling legs off a file icon, balancing, dramatic slip/recovery, peeking behind an icon, etc.
  6. **Pomodoro & Productivity (15):** putting on focus glasses, studying/typing, clock-watching, dramatic break pop-up, stretch reminder wave, session-complete cheer, etc.
- Wire all 100 cues to state triggers and personality weights from the start using modular/procedural placeholder sprites so final layered art can be dropped in without changing engine code.

### 6. Randomized Traits & Backend-Ready Gene System (Future Paid Breeding)
- **Out of Scope for Now:** Do **NOT** build user accounts, payments, networking, or online breeding yet.
- **In Scope Now (Foundation):**
  - Define a clean, versioned **Genome schema** (`genome_version`, unique pet UUID, `generation`, `parent_ids`, `mutation_seed`, and structured loci with **dominant + recessive alleles**).
  - **Deterministic Phenotype Resolver:** Given a genome, deterministically derive:
    1. **Visual Traits:** modular appearance parameters (e.g., body silhouette, color palette/markings, eyes, ears/horns/tail, accessory slot, rarity flags) rendered via layered sprite parts + shader/palette tinting.
    2. **Behavioral Traits:** personality axes (e.g., Curiosity, Affection, Laziness, Boldness/Parkour-Affinity, Appetite, Mischief, Focus-Discipline) + favorite/disliked snacks. These weights directly bias the 100-cue behavior scheduler so every avatar visibly acts differently.
  - **Clean Breeding/Backend Boundary:**
    - Put pet creation, genome serialization, and a stubbed `BreedingService` / `GeneRepository` interface behind an abstraction layer.
    - Keep genomes canonically serializable (e.g., deterministic JSON/binary format + checksum) and separate **immutable genetic identity** from **mutable care state**, so later a server can authoritatively validate ownership, perform paid breeding + inheritance/mutations, and issue signed offspring genomes to the desktop client.

---

## Architecture & Phased Build Plan
Please propose the Windows 11 architecture, exact tech stack, and folder structure first, then build in incremental milestones:
1. **Phase 1 — Lightweight Windows 11 Overlay Shell:** Transparent click-through layered window, draggable avatar, system tray icon, and idle CPU/RAM baseline.
2. **Phase 2 — Genome Engine & Modular Avatar Renderer:** Versioned genome schema, deterministic visual + behavioral trait resolver, layered/palette-swapped placeholder renderer, and randomized hatching.
3. **Phase 3 — Care, Relationship & Permadeath:** Persistent SQLite state, real-time/offline stat decay, food/snack system, mouse petting, critical warnings, permadeath flow, and memorial log.
4. **Phase 4 — 100-Cue Behavior Engine:** Data-driven 100-cue registry wired to emotional states, events, and genetic personality weights.
5. **Phase 5 — Windows 11 Desktop Icon Parkour:** Win32 desktop icon bounding-box reader + jumping/climbing/perching physics (with taskbar/window-edge fallback).
6. **Phase 6 — Pomodoro Overlay:** Timer controls, focus posture, and non-focus-stealing always-on-top break pop-up alerts.

Keep the codebase modular, well-documented, and strictly disciplined about low resource usage. Start by confirming the recommended Windows 11 stack and outlining the architecture and genome schema before writing Phase 1.
