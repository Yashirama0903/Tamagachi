# Tamagachi

An offline desktop companion for Windows 11 x64. The portable app uses Rust, Win32 and Windows SQLite. It needs no account, installer or network connection.

## Start with one pet

Exit any older build by right-clicking the pet and choosing **Exit Tamagachi**. Extract the v0.4.0 ZIP and open **Tamagachi.exe**. This preview build is unsigned.

Pick a portrait to preview a pet. Use **Back** to look around. Choose **Name pet (optional)** to set a nickname. You can also click your pet and choose **Rename** later. Leave the box empty and save to restore the original name. The green confirmation button locks in your permanent main pet. You can switch to earned friends later. Only the main pet advances quests.

| Pet | Personality | Behaviour |
| --- | --- | --- |
| Pip the red panda | Affectionate | Gains extra bond from petting |
| Ember the dragon | Bold | Jumps often and chases quickly |
| Biscuit the dog | Playful | Gains extra bond from fetch |
| Bao the panda | Laid-back | Naps often and restores more energy |
| Miso the cat | Curious | Pauses to look around and loves treats |
| Clover the rabbit | Springy | Hops and runs fastest at base speed |

Each pet also has a hidden trait assigned when the profile is created. Its effect applies immediately. Reach 35 bond with that pet to see its name and effect under **Traits**.

## Everyday controls

- Click **Roam now** on the care card or in the tray menu to start walking immediately. This clears Pause and Stay. Your pet also wanders automatically behind normal windows when the card is closed. It pauses near your pointer so you can grab it.
- The pet walks around desktop icons and their labels. Tamagachi checks positions about every three seconds through Windows accessibility. It never reads file contents or stores filenames. If Windows cannot provide positions, the pet initially avoids the left quarter of the desktop. After a successful scan it keeps the last known layout until the next successful scan.
- Drag to move it. Right-click for **Size and movement** to keep it in place, pause, reset, or keep it above apps. Small, Medium and Large are 64, 96 and 144 logical pixels, adjusted for display scaling.
- Click the pet to see its stats. Rub it with your pointer to build bond.
- Click or right-click the pet icon beside the clock, including in the hidden icons area, to feed, play or check quests. Right-clicking the pet gives the same menu. Windows controls tray placement. Hiding is disabled if the tray is unavailable.
- Choose **Play fetch** or **Play**. Drag and hold the ball still, then release to place it. Flick to send it farther. Your pet runs to the landing spot and carries the ball back. The game uses the current monitor and leaves the taskbar clear. Blocked throws land in nearby reachable space. Right-click the ball or leave it idle for 15 seconds to finish. Starting fetch resumes motion and temporarily brings the pet forward.

## Earn the other five pets

Open **Pets** and select a locked portrait to see its requirement. Which species each quest unlocks depends on your starter.

| Goal | What counts |
| --- | --- |
| 5 returns | Complete five throws with the main pet |
| 12 pets | Rub the pet until you see hearts, then repeat |
| 80 bond | Grow your relationship through care and play |
| 10 meals | Give ten accepted meals. Treats do not count for this goal |
| 7 days | Give a meal or treat on seven consecutive local calendar days |

A full pet cannot eat. Playing uses energy and makes room for more food. A missed day resets an unfinished streak. Earned friends remain available.

Names, care, quests, preferences and the starter choice are stored in `%LOCALAPPDATA%\Tamagachi\care.sqlite3`. The v0.3.0 starter and progress carry over. Upgrades from v0.2.0 keep care records and ask for a starter once. Old pet stats are available when that species is selected or unlocked. Older builds do not track quest history. The local saves are excluded from Git.

## Build on Windows

Use stable Rust for Windows x64 with its linker. The project has no external crates.

```powershell
cargo fmt --check
cargo test --locked --all-targets
cargo test --locked live_overlay -- --ignored --nocapture
cargo test --locked sample_icons -- --ignored --nocapture
cargo build --release --locked
cargo run --example package --locked
```

The icon packager creates `dist/v0.4.0/Tamagachi.exe`. See [v0.4.0 verification](docs/v0.4.0.md), [v0.3.0 verification](docs/v0.3.0.md), [v0.2.0 checks](docs/v0.2.0.md), [original overlay](docs/phase-1.md) and the [project specification](docs/tamagotchi-codex-spec.md). Future milestones include genetics, parkour and focus reminders.
