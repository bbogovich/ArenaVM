---
id: SCR-GEN-03
title: State of play overlay
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
serves: [F-EF-1]
reverse_engineered: true
hash: c4a89faa1990
pins: [definition@0.3.1]
---

E1: header | engine version, game, map | with "(paused)" when paused, then frames a second, frame time, surfaces, triangles, draws and map cluster
E2: player line | the player or camera | feet, facing, speed, grounded or airborne, crouched and ladder; or "flying at" with position and facing
E3: world lines | the level | what the level reports about what is around the player
E4: script threads | the level script | their number and the first eight; "no level script" where there is none
E5: menus | open screens | their names, "(script)" after those a script opened, or "none"
S1: shown: while Caps Lock is on and the overlay is allowed, which it is unless cleared on Game Options
S2: hidden: otherwise
I1: entry and exit: turning Caps Lock on and off
I2: the Debug Dump key writes a longer report, with every thread, the HUDs, settings and bindings, to a file, and a notice names the file
