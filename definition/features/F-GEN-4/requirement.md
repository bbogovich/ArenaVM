---
id: F-GEN-4
title: Maps and models can be taken into Blender and Godot
status: active
version: 0.3.1
rev: 0
page: HOME
slot: features
order: 60
hash: 5546931896f9
reverse_engineered: true
requires: [F-GEN-3]
---

G1: Use a game's places and characters outside the game, for personal use and fan films.
C1: Maps, models with their animations, and data files are exported from the player's own copy.
AC1: `--extract map` and `--extract model` write binary glTF files; `--extract files` writes images as PNG and copies
  sounds and music.
AC2: Every export folder holds a notice and a manifest naming each file's source and the source's SHA-256.
AC3: F6 during play exports the current map.
N1: Checked in Blender with Elite Force II's data, not in Godot. Exported maps have no vertex colours, and RoQ video is
  not exported. F6 belongs to the game loop Elite Force II uses, not to Alice's.
