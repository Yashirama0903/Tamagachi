# Tamagachi

A Windows 11 desktop companion that lives on the desktop, responds to care and reminds you to take breaks.

## Phase 1 · v0.1.0

Open **Tamagachi.exe** on Windows 11 x64. Pip, a red panda with a sprout, appears near the bottom-right corner of your primary display. No installer, network connection or account is required.

| Action | Result |
| --- | --- |
| Drag Pip | Move the pet, including between monitors |
| Click and release | Pip smiles and shows a heart |
| Right-click Pip or the tray icon | Pause motion, change size, reset position, hide or exit |
| Click the tray icon | Hide or show Pip |
| Open the app again | Return the existing pet to its starting spot |

Windows may put Pip's tray icon under the arrow next to the clock. If the shell rejects the icon, the app keeps Pip visible and retries registration. The **Hide Pip** command stays disabled until registration succeeds.

Phase 1 uses an original placeholder sprite. Positions and preferences reset on exit. Care, genetics, progression and timers come in later phases.

## Building on Windows

With stable Rust for Windows x64 and its linker installed, run the following in the project root. The project uses the Rust standard library and Windows APIs with no external crates.

```powershell
cargo fmt --check
cargo test --locked
cargo build --release --locked
cargo run --example package --locked
```

The last step embeds the Explorer icon in `dist/Tamagachi.exe`. See [Phase 1 checks and measurements](docs/phase-1.md) for the desktop tests.

## Milestones

1. Draggable overlay with transparent click-through areas and a tray menu.
2. Randomized hatching, deterministic genetics and modular sprites.
3. Offline care, bonding, critical warnings and a memorial log.
4. A personality-weighted registry of 100 actions and reactions.
5. Desktop icon parkour with screen-edge and taskbar fallbacks.
6. Focus sessions and break reminders that preserve keyboard focus.

See the [project specification](docs/tamagotchi-codex-spec.md) and [development guide](docs/codex_model_intensity_guide.md).

## Version history

Each milestone gets a numbered Git checkpoint. To inspect an earlier version, select its tag or commit in GitHub. Local pet saves and personal settings stay on the device.
