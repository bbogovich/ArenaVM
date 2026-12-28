---
id: R-GEN-009.CR-1
target: R-GEN-009
kind: correction
version: 0.10.2
date: 2026-12-28
issue: "#40"
summary: "as built (#40): TC-1 names its two tests; full screen hides the Dock and menu bar while the pointer is held"
from: 61b84281544c
to: 62d637f334b8
---

## Clauses

(none)

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -6,2 +6,4 @@
 
-A test checks which presentation the window asks of macOS in full screen and in a window.
+`only_a_held_pointer_in_full_screen_puts_the_dock_and_menu_bar_away` (what is asked for in each state) and
+`the_window_delegate_answers_full_screen_with_it` (a window delegate, given the method, answers with it; no window
+is made), both in `src/platform/macos.rs`.
--- a/prose.md
+++ b/prose.md
@@ -4,2 +4,6 @@
 
+**As built.** Ordinary full screen leaves the Dock and the menu bar on auto-hide, so a push at their edge brings
+them in. While a game holds the pointer they are hidden outright; in a menu, where the pointer is free, they behave as
+in any full-screen app. Cmd+Tab works in both.
+
 **Verification.** It fails when either slides in while the player looks around.
```
