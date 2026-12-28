---
id: A-GEN-006
title: Shared game loop of the Quake III family
status: active
version: 0.3.2
rev: 0
page: HOME
slot: architecture
order: 60
hash: 73b192ac86b1
reverse_engineered: true
---

P1: provides: the path for every game that isn't Alice: its commands and headless checks (`src/arena/mod.rs`) and the
  game loop `viewer::run` (`src/arena/viewer.rs`)
P2: provides: the game's own menu and HUD files (`src/arena/ui.rs`, `src/arena/ui_model.rs`), key and controller
  bindings (`src/arena/bindings.rs`)
P3: provides: drive routes that play a level through the real loop (`src/arena/drive.rs`) and crash reports
  (`src/arena/crash.rs`)
P4: provides: frame pacing, the window, controllers and the app bundle's folders (`src/platform/`)
U1: uses A-GEN-007 — the level's entities and scripts
U2: uses A-GEN-003 — drawing
U3: uses A-GEN-004 — movement and collision
U4: uses A-GEN-005 — sound
U5: uses A-GEN-001 — the active game
K1: The loop MUST NOT name a level or a character.
<!-- file: prose.md -->
Elite Force II is played by this loop, and Elite Force and other Quake III-family maps are walked in it. The headless
checks (`--arena-check`, `--arena-save-check`, `--arena-visit-check` and the rest) use the script world without this
loop's window: only drive routes and captured frames run `viewer::run` itself. See the implementation site's game loop
and interface pages.
