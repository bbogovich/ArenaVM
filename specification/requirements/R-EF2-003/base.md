---
id: R-EF2-003
title: Elite Force II's menus, controls and settings
status: active
version: 0.3.2
rev: 0
page: HOME
slot: requirements
order: 75
hash: ee92ad2c0027
source: [F-EF2-2]
requires: [R-GEN-005]
constrained_by: [A-GEN-006, A-EF2-001]
design: [SCR-EF2-01, SCR-EF2-02, SCR-EF2-03, SCR-EF2-04]
reverse_engineered: true
---

C1: When Elite Force II is started without a map, the game MUST open on its own main menu, and a new game started there
  MUST open its first level at the chosen skill.
C2: The game MUST scale the harm the player takes by the skill level's value in the game's gameplay database, and MUST
  NOT scale a fall.
C3: Each command on the game's controls screen MUST take a primary key, an alternate key and a controller button, and a
  key given to one command MUST leave any other.
C4: The game MUST keep the player's bindings and settings for the next run (M-GEN-002).
C5: The menus MUST be worked with the mouse, and MUST move between buttons with the arrow keys or the controller.
C6: When quick save or quick load is pressed, the game MUST save to or load `quick`, and MUST refuse to save during a
  scene or a puzzle and say so.
C7: When a level is changed to, the game MUST save to `auto`.
C8: With a level running, the load and save screens MUST list up to twelve saves, newest first, and the save screen
  MUST offer a new one first.
C9: Two seconds after the player dies or the mission fails, the game MUST show its mission failure screen, whose load of
  the last save MUST load this run's latest, or else the newest.
C10: The game MUST add Invert Look and a Debug Dump binding to the Controls screen, and the developer overlay and
  puzzle settings to Game Options.
V1: A menu, control or setting of the game does nothing where the controls screen or a clause says it works.
V2: A binding or setting is lost on the next run, or a death leaves no way back to the last save.
<!-- file: TC-1.md -->
---
id: TC-1
title: Keys and buttons
verifies: [C3, C4]
---

`a_key_moves_to_its_new_command_and_survives_a_round_trip` and `an_old_file_keeps_its_keys_over_a_new_default` in
`src/arena/bindings.rs`, and `every_command_on_the_screen_has_a_key_and_no_key_does_two_things` in
`src/games/ef2/controls.rs`. That the files are read back on the next run is checked by hand.
<!-- file: TC-2.md -->
---
id: TC-2
title: Skill
verifies: [C2]
---

`the_skill_level_scales_harm_to_the_player_but_not_falls` in `src/arena/script/acting.rs`.
<!-- file: TC-3.md -->
---
id: TC-3
title: Menus moved by controller
verifies: [C5]
---

`a_controller_moves_to_the_nearest_button_that_way` and `menus_stack_commands_the_interface_owns_and_hand_back_the_rest`
in `src/arena/ui.rs`.
<!-- file: TC-M1.md -->
---
id: TC-M1
title: Menus, saving and dying by hand
verifies: [C1, C6, C7, C8, C9, C10]
---

Manual; no automated test (see the audit's test issue). Start without a map and begin a new game; quick save, quick load
and try to save during a scene; change level; open the load and save screens from the game menu; die and load the last
save; look at the Controls and Game Options screens.
<!-- file: prose.md -->
**Requirement.**

- When Elite Force II is started without a map, the game MUST open on its own main menu, and a new game started there MUST open its first level at the chosen skill.
- The game MUST scale the harm the player takes by the skill level's value in the game's gameplay database, and MUST NOT scale a fall.
- Each command on the game's controls screen MUST take a primary key, an alternate key and a controller button, and a key given to one command MUST leave any other.
- The game MUST keep the player's bindings and settings for the next run (M-GEN-002).
- The menus MUST be worked with the mouse, and MUST move between buttons with the arrow keys or the controller.
- When quick save or quick load is pressed, the game MUST save to or load `quick`, and MUST refuse to save during a scene or a puzzle and say so.
- When a level is changed to, the game MUST save to `auto`.
- With a level running, the load and save screens MUST list up to twelve saves, newest first, and the save screen MUST offer a new one first.
- Two seconds after the player dies or the mission fails, the game MUST show its mission failure screen, whose load of the last save MUST load this run's latest, or else the newest.
- The game MUST add Invert Look and a Debug Dump binding to the Controls screen, and the developer overlay and puzzle settings to Game Options.

**Rationale.** It serves F-EF2-2. The menus are the game's own files; ArenaVM's additions are few. The video and audio pages are
shown and change nothing. No default bindings come with the game's data, so the defaults are ArenaVM's choice.

**Verification.** It fails when:

- A menu, control or setting of the game does nothing where the controls screen or a clause says it works.
- A binding or setting is lost on the next run, or a death leaves no way back to the last save.
