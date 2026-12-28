---
id: R-EF2-003.CR-2
target: R-EF2-003
kind: correction
version: 0.4.10
date: 2026-12-28
issue: "#33"
summary: "as built (#33): Enter presses the current button on every menu; the save screens' own Load, Save and Delete buttons act on the current row, and deleting asks first"
from: c7a6f9206129
to: 9422bafd2497
---

## Clauses

@ meta.design
- [SCR-EF2-01, SCR-EF2-02, SCR-EF2-03, SCR-EF2-04]
+ [SCR-EF2-01, SCR-EF2-02, SCR-EF2-03, SCR-EF2-04, DLG-EF2-01]
@ C14 insert after C13
+ When Enter or the controller's A is pressed on a menu, the game MUST press the menu's current button, except while a
+ key is being bound.
@ C15 insert after C14
+ One press MUST NOT act on the menu it opens, nor in the level it leads to.
@ C16 insert after C15
+ The load screen's Load button and the save screen's Save button MUST act on the list's current row.
@ C17 insert after C16
+ When Delete is pressed on the load or save screen, the game MUST name the save on the current row and ask before
+ deleting it.
@ C18 insert after C17
+ When the player agrees, the game MUST delete that save with everything that belongs to it, and MUST NOT delete
+ anything else or anything outside the saves folder.
@ C19 insert after C18
+ When a save can't be deleted, the game MUST say so on the list and MUST stay in the menu.
@ V4 insert after V3
+ A save is deleted without the player agreeing, or something other than the save they chose is.

## Files

```diff
--- a/TC-4.md
+++ b/TC-4.md
@@ -7,3 +7,3 @@
 `up_and_down_move_the_row_and_a_pick_returns_it`, `a_long_list_scrolls_to_keep_the_row_showing`,
-`the_wheel_scrolls_and_stops_at_the_ends`, `the_mouse_takes_the_row_only_when_it_moves`,
-`a_click_picks_the_row_under_the_mouse_and_nowhere_else` and `an_empty_or_shrunken_list_is_safe` in `src/arena/rows.rs`.
+`the_wheel_scrolls_and_stops_at_the_ends`,
+`a_click_takes_the_row_and_passing_over_others_leaves_it`, `a_double_click_picks_the_row_under_the_mouse_and_nowhere_else` and `an_empty_or_shrunken_list_is_safe` in `src/arena/rows.rs`.
--- /dev/null
+++ b/TC-5.md
@@ -0,0 +1,9 @@
+---
+id: TC-5
+title: Enter on the menus
+verifies: [C14, C15]
+---
+
+`enter_presses_the_current_button_of_a_menu` and `a_press_does_nothing_on_the_menu_it_opens` in
+`src/arena/viewer/menus.rs`. That a key being bound is left alone, and that a held Enter does nothing in the level, is
+checked by hand.
--- /dev/null
+++ b/TC-6.md
@@ -0,0 +1,12 @@
+---
+id: TC-6
+title: The save screens' own buttons
+verifies: [C16, C17, C18]
+---
+
+`the_lists_buttons_are_reached_with_right_and_act_on_the_current_row`, `delete_asks_first_and_only_yes_deletes`,
+`with_nothing_chosen_the_buttons_do_nothing` and `the_last_save_is_the_newest_once_it_is_deleted` in
+`src/arena/viewer/menus.rs`; `the_screens_button_picks_the_current_row_once` and `a_save_is_deleted_only_once_agreed_to` in
+`src/arena/rows.rs`; `deleting_a_save_takes_all_of_it_and_nothing_else`, `a_saves_name_leads_nowhere_else`,
+`a_link_among_the_saves_goes_without_what_it_leads_to` and `a_save_that_cant_be_deleted_whole_stays` in
+`src/arena/script/savestate.rs`.
--- a/TC-M1.md
+++ b/TC-M1.md
@@ -3,3 +3,3 @@
 title: Menus, saving and dying by hand
-verifies: [C1, C6, C7, C8, C9, C10, C11, C12, C13]
+verifies: [C1, C6, C7, C8, C9, C10, C11, C12, C13, C15, C19]
 ---
@@ -8,3 +8,4 @@
 and try to save during a scene; change level; open the load and save screens from the game menu, and Load Game from the main menu, with
-saves, with none and with one that can't be read; die and load the last
-save; look at the Controls and Game Options screens.
+saves, with none and with one that can't be read;
+delete one save and cancel deleting another, and delete one whose file is locked; load a save while holding Enter down;
+die and load the last save; look at the Controls and Game Options screens.
--- a/prose.md
+++ b/prose.md
@@ -15,2 +15,8 @@
 - When the save chosen can't be read or its level isn't in the game, the game MUST say so on the load screen and MUST stay in the menu.
+- When Enter or the controller's A is pressed on a menu, the game MUST press the menu's current button, except while a key is being bound.
+- One press MUST NOT act on the menu it opens, nor in the level it leads to.
+- The load screen's Load button and the save screen's Save button MUST act on the list's current row.
+- When Delete is pressed on the load or save screen, the game MUST name the save on the current row and ask before deleting it.
+- When the player agrees, the game MUST delete that save with everything that belongs to it, and MUST NOT delete anything else or anything outside the saves folder.
+- When a save can't be deleted, the game MUST say so on the list and MUST stay in the menu.
 
@@ -24 +30,2 @@
 - A binding or setting is lost on the next run, or a death leaves no way back to the last save.
+- A save is deleted without the player agreeing, or something other than the save they chose is.
```
