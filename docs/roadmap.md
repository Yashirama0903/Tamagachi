# Tamagachi 1.0 roadmap

December 30, 2026 | Windows 11 x64

## Delivered in the portable build

| Area | Player experience | Implementation |
| --- | --- | --- |
| Independent life | Pets wander, run, rest, groom, invite friends and sometimes decline. Manual play stays available. | Each pet makes its own decisions. Completing a voluntary meeting updates one of at most 15 pairs in the journal. Interrupted play earns nothing. |
| Identity | Pets have stable looks, preferences and different reactions to food, attention and exploration. | A versioned identity record stores paired alleles and a unique ID separately from care. Existing pets retain their coat and hidden trait. |
| Care | All unlocked pets need food. Two explicit decisions stand between critical hunger and permanent loss. | SQLite archives a life and hatches its successor in one transaction. The starter species and earned unlocks stay available. |
| Animation | Pets signal what they are doing with a pose and a small pixel symbol. | The build validates 100 cue definitions across six families. These reuse the species animations. |
| Desktop | Optional jumps use the space above an icon. When no icon works, pets can use the top of the active window or a work-area edge. | The route checks cover the sprite and blocked rectangles, including labels. A changed map can cancel a jump. |
| Controls | Reflective glass cards, reduced motion, opaque controls, quiet activity and keyboard navigation. | Local preferences persist across launches. Standard Windows menus and message boxes follow system conventions. |

## Further validation

Test with an ordinary Explorer desktop at 100%, 125%, 150% and 200% scaling. Move the widget between mixed-DPI monitors during a jump. Check tray recovery after Explorer restarts, foreground clicks over other apps, alarm behaviour after sleep and focus return after keyboard navigation. Check both bright and dark wallpaper with transparency on and off.

## Distribution

Keep the portable build offline. The executable is unsigned. Signing and wider distribution would require a publisher certificate and a decision about a release channel. No account system, breeding, payments or cloud sync are planned for this version.
