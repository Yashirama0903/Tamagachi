# Tamagachi

A small, offline desktop pet for Windows 11 x64. Version 0.2.0 adds feeding, fetch, independent care histories and six original pixel pets.

## Meet your pet

Exit any older copy by right-clicking the pet and selecting **Exit Tamagachi**. Extract the ZIP and run **Tamagachi.exe**. The portable build is unsigned. It needs no installer or account.

The care card appears on launch. If it closes, click the pet once to reopen it. All care controls work without the tray icon.

| What to do | How |
| --- | --- |
| Feed | Choose **Meal** for fullness or **Treat** for a bigger mood boost. Watch the stats change as your pet eats. |
| Play | Choose **Play**. Click **Throw!** when the ball reaches the green area. The target moves between throws. Try for three catches. |
| Pet | Move the pointer back and forth across the pet without holding a button. |
| Rest | Choose **Nap** to regain energy. |
| Switch pets | Click the green species name at the top of the card and select a portrait. |
| Let your pet roam | Close the card with **×** and move the pointer away. Drag the pet to move it yourself. |
| Change settings | Right-click the pet for **Stay in place**, **Pause motion**, size, position, tray status and exit. |

Choose Pip the red panda, Ember the dragon, Biscuit the dog, Bao the panda, Miso the cat or Clover the rabbit. Each keeps its own fullness, mood, energy, health and bond. Time passes between visits. Pets cannot die in this build.

The app saves care to `%LOCALAPPDATA%\Tamagachi\care.sqlite3` and records the last selected pet in `active.pet`. Settings and window position reset on exit. If Windows refuses the tray icon, the pet stays accessible on the desktop and hiding is disabled.

## Building on Windows

Use stable Rust for Windows x64 and its linker. The implementation uses the Rust standard library, Win32 and Windows SQLite with no third-party crates.

```powershell
cargo fmt --check
cargo test --locked --all-targets
cargo build --release --locked
cargo run --example package --locked
```

The packager adds the Explorer icon to `dist/v0.2.0/Tamagachi.exe`. See [care and play checks](docs/v0.2.0.md) and [original overlay checks](docs/phase-1.md).

## Roadmap

Hatching, genetics, progression, additional ambient behaviours, desktop obstacle navigation and focus reminders remain future work. See the [project specification](docs/tamagotchi-codex-spec.md) and [development guide](docs/codex_model_intensity_guide.md).

Numbered Git tags preserve source versions. Live pet saves and personal settings stay off GitHub.
