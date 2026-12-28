---
id: F-EF-2
title: Elite Force can be played
status: active
version: 0.2.0
rev: 0
page: HOME
slot: features
order: 30
hash: 7fe5eee89a7e
source: [SRC-2]
requires: [F-EF-1]
---

G1: Play the first Elite Force's single-player campaign on a current Mac.
C1: Characters, weapons and placed objects appear and animate.
C2: Levels run their own scripts: doors, scenes, dialogue and objectives.
C3: Weapons, enemies, teammates, menus and saves work.
AC1: A placed object or character of the game is drawn where the original draws it.
AC2: The first campaign level can be played from its start to its exit.
<!-- file: prose.md -->
**Problem.** The game's rules shipped as a closed Windows program, and no open engine runs its campaign.

**Change.** Built in stages: models, then level scripts, then the rules. Only the first two are queued.
