---
id: UXD-1
title: Screens drawn from game data are not designed here
status: active
version: 0.0.1
rev: 0
maturity: draft
serves: [F-EF2-2]
affects: [F-EF2-2, F-EF2-1]
reverse_engineered: true
hash: af76c3d2275a
pins: [definition@0.3.1]
---

D1: A screen whose layout, words and pictures come from the player's game data has no screen item. For Elite Force II these are the main, new game, game, options, controls, video, audio, load, save, mission failure, credits, secrets and training screens, their prompts, the loading screens, the HUDs, conversation choices and the tricorder's puzzle screens.
D2: What ArenaVM adds to them, or draws over the game itself, has screen items.
Y1: They are the original game's design, read from its files at run time; ArenaVM reproduces them and ships none of them. `docs/games/ef2/MENUS.md` on the code branch says which work.
A1: rejected: an item and a mockup for each such screen — it would copy a rights holder's design into a public repository and drift from the data.
