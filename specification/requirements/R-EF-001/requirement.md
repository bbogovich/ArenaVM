---
id: R-EF-001
title: An Elite Force app opens on its maps
status: active
version: pending
rev: 1
page: HOME
slot: requirements
order: 40
hash: 78b850e30996
source: [F-EF-1]
requires: [R-GEN-001]
pins: [specification@0.3.2]
---

C1: With Elite Force's data the app MUST open on a list of its maps and start the one chosen.
C2: The packaging tool MUST build an app for Elite Force from the player's own copy, named `ef`.
C3: The game MUST have its own profile, so that its saves and settings are its own.
C4: A map started from that list MUST be asked its skill first, by the names the data gives the skills, and "New Game" above the maps MUST start the campaign's first one.
V1: The app opens a map unasked, or shares a folder with another game.
