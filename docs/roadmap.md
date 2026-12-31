# Tamagachi development roadmap

Updated December 30, 2026 · Windows 11 x64 · Proposed sequence after v0.10.0

The next priority is to make each pet recognizable through its decisions, even when several pets share a screen. All milestones keep existing starters, names, learned preferences, unlocked friends and timer deadlines. The app remains usable offline.

## Where the project stands

| Area | Working today | Remaining work |
| --- | --- | --- |
| Desktop | Native overlay, tray fallback, foreground control, six pets, route checks | Verify topmost placement and the tray on a normal Explorer desktop |
| Identity | Stable coat, sparkle, affinity, personality and favorites | Versioned identity and deterministic trait inheritance |
| Care | Offline needs, feeding routines, bond and quests | Graduated distress warnings and a decision on permanent loss |
| Behaviour | Weighted solo decisions, independent routes, invitations, five shared activities | Longer social memory, a cue registry and more expressive transitions |
| Exploration | Icon avoidance, inspections, cursor response and fetch | Optional ledge movement without crossing labels |
| Focus | Presets, adjustable durations, persistent countdown and climb alerts | Accessibility and multi-display regression checks |

## v0.11 · Social memory and reliability

1. Record completed voluntary meetings for each unordered pair. Keep at most 15 rows for six pets. Store a recent activity, a bounded familiarity score and the last meeting time. Never save cursor coordinates or desktop item names. Update at the end of a meeting, with no write for an interruption.
2. Let an eager pet signal an invitation. A shy or tired friend may wait or decline. Give the inviter a short solo activity on refusal. Limit retries and keep a chance to approach less familiar friends.
3. Make the Traits panel explain the last choice in one short phrase, such as “Resting after a chase.” Include a quieter activity setting alongside existing Pause and Stay.
4. Test with two to six windows, mixed DPI, two monitors, a sleeping PC, a moving widget and a failed icon scan. Check topmost hit testing, tray recovery and keyboard focus on a desktop without a full-screen foreground app.

**Acceptance** · An unattended pair meets and separates again. A third friend can join the rotation. Repeated interruptions give no familiarity or quest credit. Restart preserves preferences. Compare five-minute runs with one and six pets, both with and without the biome. Keep idle use below 2% of one logical core on the reference machine.

## v0.12 · Identity and personality

Introduce a versioned genome record separate from mutable care. Include an immutable identifier, generation, optional parent identifiers, mutation seed and paired alleles. Resolve the existing coat, markings, hidden trait and cursor response first. Add curiosity, affection, energy, boldness, appetite, mischief and focus as bounded decision weights.

**Acceptance** · Migrate copies of older profiles transactionally. Snapshot all six species across poses before and after migration. Existing appearance, starter lock, progress and deadline must match. A failed migration leaves the old save usable. Keep accounts, payments, networking and breeding outside this release.

## v0.13 · Animation catalogue

Inventory rendered actions before counting them. Each entry needs an ID, trigger, eligibility rules, personality weights, cooldown, duration, interruption rules and a visible result. Keep one registry as the source of truth and validate it at build time. Add missing cues in reviewable batches.

| Cue family | Target | Example |
| --- | ---: | --- |
| Ambient | 20 | Watch passing leaves |
| Emotions and distress | 20 | Seek a nearby friend |
| Food | 15 | Recognize a favorite snack |
| Play and affection | 15 | Invite a friend to race |
| Desktop exploration | 15 | Balance above a ledge |
| Focus and breaks | 15 | Stretch when a session ends |

**Acceptance** · All 100 entries have distinct triggers or visibly distinct actions. Each has a reachable test case and a safe cancellation path. Keep unreleased ledge cues disabled until the geometry tests pass.

## v0.14 · Safe exploration

Prototype perching in clear space above an icon. Treat its rectangle and text as blocked throughout the animation. Validate the full swept sprite area, cancel if the map changes, and return to an ordinary walk when the landing zone is too small. Use the work-area edge when icon positions are unavailable. Keep this optional.

**Acceptance** · No test path crosses a label, the biome, a taskbar or a monitor boundary. A user drag, focus alert or Pause takes priority at every stage.

## Before 1.0 · Care policy, accessibility and release

- Add clear warnings and recovery actions before considering irreversible outcomes. The original brief requests permanent loss, while the current game promises a permanent starter. Decide how replacement, absence, unlocks and a memorial would work before changing a live save. Keep the current health floor in the meantime.
- Add an opaque high-contrast option, reduced motion and keyboard navigation for every panel. Check readability on bright and dark backgrounds at 100%, 125%, 150% and 200% scaling.
- Run upgrade and rollback rehearsals on disposable profiles. Verify notification area recovery, timer alerts across sleep, CPU and memory, release signing status, package contents and GitHub tags before a stable release.
