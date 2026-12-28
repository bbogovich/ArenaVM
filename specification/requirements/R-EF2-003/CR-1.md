---
id: R-EF2-003.CR-1
target: R-EF2-003
kind: correction
version: 0.4.7
date: 2026-12-28
issue: "#19"
summary: "as built (#19): one list of saves for the main menu and a level, worked by keyboard too, scrolling, and saying when it is empty or a save can't be read"
from: ee92ad2c0027
to: c7a6f9206129
---

## Clauses

@ C8 edit
~ [-With-]{+From the main menu and in+} a [-level running,-]{+level,+} the load and save screens MUST list [-up-]{+every+} [-to twelve saves,-]{+save,+} newest first,{+ twelve at a time,
~ scrolling to the rest,+} and the save screen[-
~ -]{+ +}MUST offer a new one first.
@ C11 insert after C10
+ A save MUST be chosen from the list with the keyboard, the mouse or the controller, and the list MUST show which row
+ is current.
@ C12 insert after C11
+ When there are no saves, the load screen MUST say so.
@ C13 insert after C12
+ When the save chosen can't be read or its level isn't in the game, the game MUST say so on the load screen and MUST
+ stay in the menu.
@ V3 insert after V2
+ A save made in a level can't be found and loaded from the main menu.

## Files

```diff
--- /dev/null
+++ b/TC-4.md
@@ -0,0 +1,9 @@
+---
+id: TC-4
+title: Choosing a save
+verifies: [C8, C11]
+---
+
+`up_and_down_move_the_row_and_a_pick_returns_it`, `a_long_list_scrolls_to_keep_the_row_showing`,
+`the_wheel_scrolls_and_stops_at_the_ends`, `the_mouse_takes_the_row_only_when_it_moves`,
+`a_click_picks_the_row_under_the_mouse_and_nowhere_else` and `an_empty_or_shrunken_list_is_safe` in `src/arena/rows.rs`.
--- a/TC-M1.md
+++ b/TC-M1.md
@@ -3,3 +3,3 @@
 title: Menus, saving and dying by hand
-verifies: [C1, C6, C7, C8, C9, C10]
+verifies: [C1, C6, C7, C8, C9, C10, C11, C12, C13]
 ---
@@ -7,3 +7,4 @@
 Manual; no automated test (see the audit's test issue). Start without a map and begin a new game; quick save, quick load
-and try to save during a scene; change level; open the load and save screens from the game menu; die and load the last
+and try to save during a scene; change level; open the load and save screens from the game menu, and Load Game from the main menu, with
+saves, with none and with one that can't be read; die and load the last
 save; look at the Controls and Game Options screens.
--- a/prose.md
+++ b/prose.md
@@ -9,5 +9,8 @@
 - When a level is changed to, the game MUST save to `auto`.
-- With a level running, the load and save screens MUST list up to twelve saves, newest first, and the save screen MUST offer a new one first.
+- From the main menu and in a level, the load and save screens MUST list every save, newest first, twelve at a time, scrolling to the rest, and the save screen MUST offer a new one first.
 - Two seconds after the player dies or the mission fails, the game MUST show its mission failure screen, whose load of the last save MUST load this run's latest, or else the newest.
 - The game MUST add Invert Look and a Debug Dump binding to the Controls screen, and the developer overlay and puzzle settings to Game Options.
+- A save MUST be chosen from the list with the keyboard, the mouse or the controller, and the list MUST show which row is current.
+- When there are no saves, the load screen MUST say so.
+- When the save chosen can't be read or its level isn't in the game, the game MUST say so on the load screen and MUST stay in the menu.
 
@@ -19,2 +22,3 @@
 - A menu, control or setting of the game does nothing where the controls screen or a clause says it works.
+- A save made in a level can't be found and loaded from the main menu.
 - A binding or setting is lost on the next run, or a death leaves no way back to the last save.
```
