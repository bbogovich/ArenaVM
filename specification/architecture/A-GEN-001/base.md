---
id: A-GEN-001
title: Entry point, game profiles and rules
status: active
version: 0.3.2
rev: 0
page: HOME
slot: architecture
order: 10
hash: 8a14fe761269
reverse_engineered: true
---

P1: provides: start-up (`src/main.rs`), which sets the working folder and hands the run to Alice's code or to the
  shared loop
P2: provides: `games::detect`, which names a game's profile from its data, and `games::activate` and `games::active`,
  which hold the running game's (`src/games/mod.rs`)
P3: provides: `Profile`, a game's measurements (speeds, body, eye, steps, falls), and `Rules`, the names, values and
  functions a game adds; each rule left out by a game that doesn't do it
U1: uses A-GEN-002 — the data a profile is detected from
K1: Shared code MUST take a game's differences from the active profile and its rules (R-GEN-001).
K2: One run of the program MUST activate at most one profile.
<!-- file: prose.md -->
The boundary between the games. A game is a folder of `src/games/` that declares a `Profile`; shared code asks the active
one and names no game, except for what `tools/boundary_offenders.py` still lists. A world holds its own pointer to the
rules, so tests can run the shared loop with a game that declares nothing. Before anything is activated, `active` gives
Alice's profile. Built description: the implementation site's Architecture and Game profiles pages.
