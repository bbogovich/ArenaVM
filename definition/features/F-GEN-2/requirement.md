---
id: F-GEN-2
title: A saved game goes on as it was
status: active
version: 0.3.1
rev: 1
page: HOME
slot: features
order: 15
hash: edd3c0faefbf
reverse_engineered: true
requires: [F-GEN-3]
---

G1: Stop playing at any moment outside a scene and go on later from the same moment.
C1: A loaded game stands as it did when it was saved, with what was under way still under way.
C2: A save holds no game content, so it needs the player's own game data to load.
AC1: On Elite Force II's data, `--arena-save-check` saves and restores every level that has a script, reports no
  difference, and exits non-zero when any level differs.
AC2: A save made by an earlier version still loads; what that version didn't keep starts afresh.
N1: Elite Force II starts these afresh on load: a character's AI (from the start of its state machine), a character's
  upper-body clip and the blend between two clips, its drift, and how far a weapon's spread had grown. A save can't be
  made during a scene, and waits while a tricorder puzzle is open.
N2: Alice keeps the save format and save screen she came with; AC1 does not cover her.
