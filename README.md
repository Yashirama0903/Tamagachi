# Tamagachi

An offline desktop companion for Windows 11 x64. The portable app uses Rust, Win32 and Windows SQLite. It needs no account, installer or network connection.

## Start with one pet

Exit any older build by right-clicking the pet and choosing **Exit Tamagachi**. Extract the v1.0.0 ZIP and open **Tamagachi.exe**. This build is unsigned.

Pick a portrait to preview a pet. Use **Back** to look around. Choose **Name pet (optional)** to set a nickname. You can also click your pet and choose **Rename** later. Leave the box empty and save to restore the original name. The green confirmation button locks in your starter species. Every pet, including your starter, can die after two explicit warnings. You can switch to earned friends later. Only the main pet advances quests.

| Pet | Personality | Behaviour |
| --- | --- | --- |
| Pip the red panda | Affectionate | Gains extra bond from petting |
| Ember the dragon | Bold | Jumps often and chases quickly |
| Biscuit the dog | Playful | Gains extra bond from fetch |
| Bao the panda | Laid-back | Naps often and restores more energy |
| Miso the cat | Curious | Pauses to look around and loves treats |
| Clover the rabbit | Springy | Hops and runs fastest at base speed |

Each pet also has a hidden trait assigned when the profile is created. Its effect applies immediately. Reach 35 bond with that pet to see its name and effect under **Traits**.

## Bring friends onto the desktop

1. Click your pet and select **Show biome**. Unlock another pet through **Pets** if your starter is alone.
2. Hold an unlocked animal in the scene, drag it outside the widget and release. Repeat for up to six different pets. Dragging the same species again moves it. A short click still switches the selected pet.
3. Click a desktop friend to select it and open care. The two pets trade roles without losing their individual care records. The selected pet handles fetch and the shared Pomodoro timer. Only the starter species earns quest progress.
4. Drag a pet back into the scene to return it. At least one pet stays on the desktop. Right-click an extra pet to return it directly, or right-click the selected pet and choose **Return friends to biome** to bring everyone else home.

Friends remain on the desktop when the widget closes. Their placement is saved locally and restored on launch. They take short walks, pant, lick a paw, clean an ear and yawn. Pause, size, Stay and Keep above apps apply to the group. Extra pets settle down during a timer session.

A stable seed gives each species a stable coat pattern and a 25% chance of a shiny palette with twinkling accents. Existing profiles keep the same starter and progress.

## Bring pets to the foreground

Click a pet and choose **Bring to front** on its care card. All your desktop pets stay above ordinary app windows until you choose **Send to back**. The setting is saved when you quit. The biome stays on the desktop.

If another app covers the pets, open **Tamagachi.exe** again to bring up the care card without resetting their positions. You can also right-click the selected pet or its tray icon and choose **Bring pets to front** or **Send pets to back**. The existing **Size and movement** > **Keep above apps** checkmark follows the same setting.

Dragging, fetch and a timer alert can temporarily bring the selected pet forward even in desktop mode. Exclusive full-screen apps can cover Windows overlays.

## Independent play

Close the care card and move the pointer away from the pet. Every pet on the desktop makes its own choices. A healthy, energetic pet sets out on its first free turn and tries another outing after at most three quieter choices. Short walks and quick runs use separate destinations for each pet. Only a deliberate **Roam now** or fetch uses the long routing path.

The dog's playful nature and a learned preference for fetch make runs more likely. A curious cat investigates icons more often. A tired pet favors rest and avoids sprints. An active pair can invite one another to play a game of copycat. One rolls, the other follows, then both jump. A pair short on running room can switch to a high five. A pet that just played with one friend looks for a different available partner next time.

The translucent controls use the app's landscape and lighting for reflections. Moving the pointer across a button shifts its highlight. The native Windows menu and text entry dialog keep their system controls.

Open **Traits** for a recent activity, or **Pet journal and friendships** to see seven personality scores, snack preferences and playmates. A completed spontaneous meeting builds familiarity. A shy or tired pet can decline. The 100 entries in [the cue catalogue](cues.toml) combine event triggers, personality weights, cooldowns, existing animation poses and pixel symbols.

## Movement and accessibility

Right-click the selected pet. **Bring a friend outside** brings out any unlocked companion without dragging. **Size and movement** offers Quiet play, Reduce motion, Opaque high contrast and Ledge jumps. Jumps are opt-in. A pet can land above an accessible icon, the active window or near the edge of the work area. Reduce motion takes priority over automatic travel and paired play.

Choose **Keyboard controls** from the menu. Tab, Shift+Tab and the arrow keys move the highlight. Enter and Space select a control. Escape closes the panel. Windows controls keyboard focus.

## Tricks and playmates

Right-click the selected pet and choose **Show a trick** to see it stretch, sneeze, scratch, roll over or chase its tail. The same tricks come up on their own.

With two or more pets on one screen, close the care card and leave some room to move. A pair can chase each other, high-five, cuddle or nap together. Choose **Play together** from the selected pet's menu to start a specific activity. One pair plays at a time. Dragging either pet interrupts play. **Stay in place**, **Pause motion**, fetch and Pomodoro sessions suspend paired activities. These animations leave food, energy and quests unchanged.

Open **Traits** to see your pet's cursor response and favorite activity. Biscuit follows a nearby pointer, Miso watches it and Clover may hop away. The other pets get a stable response from their profile. Pets stop when you reach for them and sometimes peek beside an accessible desktop icon. Cursor positions are never saved.

## Everyday controls

- Click **Roam now** (**Resume** while paused or staying put) on the care card or in the tray menu to start walking immediately. This clears Pause and Stay. Your pet also wanders automatically behind normal windows when the card is closed. It pauses near your pointer so you can grab it.
- The pet walks around desktop icons and their labels. Tamagachi checks positions about every three seconds through Windows accessibility. It never reads file contents or stores filenames. If Windows cannot provide positions, the pet initially avoids the left quarter of the desktop. After a successful scan it keeps the last known layout until the next successful scan.
- Drag to move it. Right-click for **Size and movement** to keep it in place, pause, reset, or keep it above apps. Small, Medium and Large are 64, 96 and 144 logical pixels, adjusted for display scaling.
- Click the pet to see its stats. Rub it with your pointer to build bond.
- Click or right-click the pet icon beside the clock, including in the hidden icons area, to feed, play or check quests. Right-clicking the pet gives the same menu. Windows controls tray placement. Hiding is disabled if the tray is unavailable.
- Choose **Play fetch** or **Play**. Drag and hold the ball still, then release to place it. Flick to send it farther. The plain red ball keeps its size during the throw and return. Your pet runs to the landing spot and carries the ball back. The game uses the current monitor and leaves the taskbar clear. Blocked throws land in nearby reachable space. Right-click the ball or leave it idle for 15 seconds to finish. Starting fetch resumes motion and temporarily brings the pet forward.

## Pomodoro

Click the pet and choose **Pomodoro timer** or use the tray. Choose a focus and break preset (15/5, 25/5 or 50/10 minutes) or use the minus and plus buttons. Set focus from 1 to 99 minutes and breaks from 1 to 60. The starting values are 25 and 5 minutes. Start focus to see your pet hold a clock on the desktop. Click the pet and its countdown for pause, resume or stop. The ring shows how much time is left. Mint indicates focus and gold indicates a break. The back arrow returns to care without stopping the timer. Length changes apply to the next session.

When time runs out your pet peeks over the lower edge of the active screen and climbs into view. It holds up 00:00 as the reminder opens. Click the climbing pet to skip to the reminder. Pause motion skips the animation too. Responding to the reminder returns the pet to its desktop spot. Start a break or another focus block, snooze five minutes or dismiss. Windows controls what can appear over an exclusive full-screen game. The reminder uses a desktop overlay and needs no browser access. The timer remembers its deadline across sleep and relaunch. Leave the app running to see alerts as they happen.

## Biome widget

Click **Show biome**, then drag the sky to move the window. Drag any edge to change one dimension or a corner to change both. The dots at the bottom right mark a resize grip. Windows display scaling applies to the minimum size of 238 by 190 logical pixels. Click a roaming animal to switch to it or drag it outside to put it on the desktop. The gold shadow marks the active pet. The footer opens the quest list. Close the widget with the cross, or toggle it from the pet menu. Its visibility, position and size are saved.

The scene follows the PC's local time and Northern Hemisphere seasons. Clouds drift, cabin smoke rises and leaves, petals or snow move across the landscape. The dragon beats its wings and lifts off, the rabbit hops, the dog bounds, the panda sways, the cat steps lightly and the red panda trots with its striped tail. The desktop pet and the widget residents use the same renderer.

## Hunger, permanent loss and the Memorial

Check **Pets** for the food level of every unlocked pet, including biome residents. Select a hungry pet and offer a meal. The care card offers a rotating treat. Right-click and choose **Choose a treat** to pick Berry, Oat, Apple or Honey yourself.

1. At zero fullness and 25 health or less, a feeding prompt offers an immediate meal. Choose **Yes** to feed. **No** schedules a final warning after 24 hours.
2. Only **No** on the final warning starts the six-hour deadline. Offline time counts. A meal or treat before the deadline clears the warning. Missing both prompts during a long absence cannot start the countdown. Routine reminder settings do not disable critical warnings. Prompts wait during full-screen apps and timer sessions. An existing deadline keeps running.
3. When time runs out the pet is permanently lost. Its name, traits, coat, time together, bond, genome summary and cause are preserved under **Memorial**. The game automatically hatches a new pet of the same species. The new pet has its own identity, care, habits and relationships. Earned unlocks and household quest progress remain. For older saves, recorded lifetime starts with the 1.0 identity migration.

## Care and habits

Each pet remembers its most frequent activity over the last 14 calendar days. Meals, treats, fetch, naps and rubs count separately. An activity needs three accepted actions in different minutes to become a favorite. The most recent activity wins a tie. Favorites influence idle animations and what pets do together. Recent attention, hunger, tiredness, boredom and long gaps between visits also affect expressions and care hints.

A meal adds 34 fullness. One point lasts 1,000 seconds, so normal care works out to two or three meals per day. Each fetch costs one extra point. Mood drops about one point per hour, energy recovers passively and bond stays earned.

A pet can ask for food at 22 fullness or below. Each species can also learn times for meals, fetch and naps. The app looks for a matching half-hour either side of the current time on at least three distinct days in the preceding two weeks. It skips suggestions that conflict with current needs and waits at least three hours between prompts per pet. Care prompts stay quiet during focus and breaks. Toggle **Care reminders** in the right-click menu to silence prompts. This does not erase the local history. Only in-app care events contribute.

The held ball follows the mouse with v0.4 tracking. Velocity comes from the cursor even when an icon nudges the visible ball aside. The ball checks obstacles during flight and bounces. A low overhang can flatten the arc. The biome also counts as an obstacle.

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
cargo test --locked autonomous_desktop -- --ignored --nocapture
cargo test --locked live_overlay -- --ignored --nocapture
cargo test --locked sample_icons -- --ignored --nocapture
cargo test --release --locked six_pet_session -- --ignored --nocapture
cargo build --release --locked
cargo run --example package --locked
```

The icon packager creates `dist/v1.0.0/Tamagachi.exe`. Add the launch notes from `docs/Start-Here.txt` beside the executable before zipping. See [v1.0.0 verification](docs/v1.0.0.md), [v0.10.0 verification](docs/v0.10.0.md), [v0.9.0 verification](docs/v0.9.0.md), [v0.8.0 verification](docs/v0.8.0.md), [v0.7.0 verification](docs/v0.7.0.md), [v0.6.0 verification](docs/v0.6.0.md), [v0.5.0 verification](docs/v0.5.0.md), [v0.4.0 verification](docs/v0.4.0.md), [v0.3.0 verification](docs/v0.3.0.md), [v0.2.0 checks](docs/v0.2.0.md), [original overlay](docs/phase-1.md) and the [project specification](docs/tamagotchi-codex-spec.md). See the [development roadmap](docs/roadmap.md) for current coverage and remaining device checks.
