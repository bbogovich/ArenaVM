---
id: SCR-GEN-02
title: Map view and developer line
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
serves: [F-EF-1, F-GEN-4 (E3)]
reverse_engineered: true
hash: 355329675a9e
pins: [definition@0.3.1]
---

E1: view | the loaded map | the whole window, through the player's eyes or the free camera
E2: developer line | map name, its number of all, camera position, frames a second, walking or flying | in developer mode only, top left in white, followed by "` maps  [ ] next  V walk/fly  Hold Return hurry  F2 fullbright  T material  F6 export"
E3: status line | the last developer action | yellow under the developer line: "No room to stand here", "Exported to <folder>", "Export failed: <reason>" or "The script asked for a map that isn't there: <name>"; it stays until another replaces it
S1: walking: on foot with collision, by the game's movement keys
S2: flying: W and S along the view, A and D sideways, Q and E down and up, Shift faster; the start state where there is no room to stand or with `--fly`
S3: developer mode off: no developer line; the backquote, bracket and Return keys do nothing for it
I1: entry: a map chosen in SCR-GEN-01, `--map`, or a level change
I2: F1 → developer mode on or off
I3: V → walk or fly; F2 → lighting off or on; F6 → export the map; T → print the materials in view to the terminal
I4: in developer mode: backquote → SCR-GEN-01; `]` and `[` → the next and previous map, started afresh; Return held → scripts and world run 8 times as fast
I5: Esc → the game menu where the data has one (during a skippable scene it skips the scene instead); otherwise it releases or takes back the mouse
