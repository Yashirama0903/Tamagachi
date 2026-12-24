# Tamagachi

A Windows 11 desktop companion that lives on the desktop, responds to care and reminds you to take breaks.

## Project status

**v0.0.0** captures the design before implementation. There is no executable in this checkpoint.

The planned stack is Rust for Windows x64, Win32 layered windows, Direct2D for compositing modular sprites, and SQLite for local saves. Idle rendering should stop when the sprite is still. The first milestone measures CPU and memory use on Windows.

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
