---
id: TC-1
title: What the window asks for
verifies: [C1, C2]
---

`only_a_held_pointer_in_full_screen_puts_the_dock_and_menu_bar_away` (what is asked for in each state) and
`the_window_delegate_answers_full_screen_with_it` (a window delegate, given the method, answers with it; no window
is made), both in `src/platform/macos.rs`.
