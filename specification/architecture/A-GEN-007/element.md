---
id: A-GEN-007
title: Script world and characters
status: active
version: 0.3.2
rev: 0
page: HOME
slot: architecture
order: 70
hash: 0a3abaafb808
reverse_engineered: true
---

P1: provides: the level script compiler and its cooperative virtual machine (`src/arena/script/lang.rs`, `vm.rs`)
P2: provides: the `World` of entities, triggers, motion, cameras and dialogue that scripts act on, and the commands on
  it (`src/arena/script/`)
P3: provides: characters and animated props, their state machines, navigation and cinematics (`src/arena/actors/`)
P4: provides: the player's weapons and items, and the gameplay database (`src/arena/script/arsenal.rs`,
  `src/arena/gameplay.rs`)
P5: provides: the state of play as data, for saves (`src/arena/script/savestate.rs`)
U1: uses A-GEN-002 — scripts, definitions and state machines
U2: uses A-GEN-004 — sight, footing and what stops a shot
U3: uses A-GEN-001 — the rules of the active game
K1: A command the engine doesn't know MUST be counted and the script carried on.
K2: State that play changes and a level's data can't rebuild SHOULD be held by the save and compared by the save check
  (R-GEN-004).
