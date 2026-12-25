# Tamagachi

An offline desktop companion for Windows 11 x64. The portable app uses Rust, Win32 and Windows SQLite. It needs no account, installer or network connection.

## Start with one pet

Exit any older build by right-clicking the pet and choosing **Exit Tamagachi**. Extract the v0.7.0 ZIP and open **Tamagachi.exe**. This preview build is unsigned.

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
- Choose **Play fetch** or **Play**. Drag and hold the ball still, then release to place it. Flick to send it farther. The plain red ball from v0.3 keeps its original appearance throughout the throw. Your pet runs to the landing spot and carries the ball back. The game uses the current monitor and leaves the taskbar clear. Blocked throws land in nearby reachable space. Right-click the ball or leave it idle for 15 seconds to finish. Starting fetch resumes motion and temporarily brings the pet forward.

## Pomodoro

Click the pet and choose **Pomodoro timer** or use the tray. Choose a focus and break preset (15/5, 25/5 or 50/10 minutes) or use the minus and plus buttons. Set focus from 1 to 99 minutes and breaks from 1 to 60. The starting values are 25 and 5 minutes. Start focus to see your pet hold a clock on the desktop. Click the pet and its countdown for pause, resume or stop. The ring shows how much time is left. Mint indicates focus and gold indicates a break. The back arrow returns to care without stopping the timer. Length changes apply to the next session.

When time runs out your pet peeks over the lower edge of the active screen and climbs into view. It holds up 00:00 as the reminder opens. Click the climbing pet to skip to the reminder. Pause motion skips the animation too. Responding to the reminder returns the pet to its desktop spot. Start a break or another focus block, snooze five minutes or dismiss. Windows controls what can appear over an exclusive full-screen game. The reminder uses a desktop overlay and needs no browser access. The timer remembers its deadline across sleep and relaunch. Leave the app running to see alerts as they happen.

## Biome widget

Click **Show biome**, then drag the sky to move the window. Drag any edge to change one dimension or a corner to change both. The dots at the bottom right mark a resize grip. Windows display scaling applies to the minimum size of 238 by 190 logical pixels. Click a roaming animal to switch to it. The gold shadow marks the active pet. The footer opens the quest list. Close the widget with the cross, or toggle it from the pet menu. Its visibility, position and size are saved.

The scene follows the PC's local time and Northern Hemisphere seasons. Clouds drift, cabin smoke rises and leaves, petals or snow move across the landscape. The dragon beats its wings and lifts off, the rabbit hops, the dog bounds, the panda sways, the cat steps lightly and the red panda trots with its striped tail. The desktop pet and the widget residents use the same renderer.

## Care and habits

A meal adds 34 fullness. One point lasts 1,000 seconds, so normal care works out to two or three meals per day. Each fetch costs one extra point. Mood drops about one point per hour, energy recovers passively and bond stays earned.

A pet can ask for food at 22 fullness or below. Each species can also learn times for meals, fetch and naps. The app looks for a matching half-hour either side of the current time on at least three distinct days in the preceding two weeks. It skips suggestions that conflict with current needs and waits at least three hours between prompts per pet. Care prompts stay quiet during focus and breaks. Toggle **Care reminders** in the right-click menu to silence prompts. This does not erase the local history. Only in-app care events contribute.

The held ball follows the mouse with v0.4 tracking. Velocity comes from the cursor even when an icon nudges the visible ball aside. Sparks and spin begin on release. The ball checks obstacles during flight and bounces. A low overhang can flatten the arc. The biome also counts as an obstacle.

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

Names, care, quests, preferences and the starter choice are stored in `%LOCALAPPDATA%\Tamagachi\care.sqlite3`. Timer preferences, deadlines, widget position and recent habits are stored in the same local database. Starter and progress from v0.3.0 and v0.4.0 carry over. Upgrades from v0.2.0 keep care records and ask for a starter once. Old pet stats are available when that species is selected or unlocked. Older builds do not track quest history. The local saves are excluded from Git.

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

The icon packager creates `dist/v0.7.0/Tamagachi.exe`. See [v0.7.0 verification](docs/v0.7.0.md), [v0.6.0 verification](docs/v0.6.0.md), [v0.5.0 verification](docs/v0.5.0.md), [v0.4.0 verification](docs/v0.4.0.md), [v0.3.0 verification](docs/v0.3.0.md), [v0.2.0 checks](docs/v0.2.0.md), [original overlay](docs/phase-1.md) and the [project specification](docs/tamagotchi-codex-spec.md). Future milestones include genetics and parkour.
