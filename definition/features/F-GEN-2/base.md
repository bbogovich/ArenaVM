---
id: F-GEN-2
title: A saved game goes on as it was
status: active
version: 0.3.0
rev: 0
page: HOME
slot: features
order: 15
hash: bb53a848c122
reverse_engineered: true
---

G1: Stop playing at any moment outside a scene and go on later from the same moment.
C1: A loaded game stands as it did when it was saved, with what was under way still under way.
C2: A save holds no game content, so it needs the player's own game data to load.
AC1: After saving and loading, a player notices nothing moved, resized, stopped or lost, apart from the small things the documents list as starting afresh.
<!-- file: prose.md -->
**Problem.** A load that loses something breaks the level it is loaded into: a machine stands still, a character has the
wrong size, an item can't be taken.

**Change.** The state of play is saved as it is, and every level is checked for losses at each gate.
