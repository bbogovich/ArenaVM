---
id: F-GEN-6
title: A test run leaves the developer's Mac alone
status: active
version: 0.5.0
rev: 0
page: HOME
slot: features
order: 65
hash: 00002f367700
source: [SRC-4]
---

G1: Run the game for a test while going on working at the same computer.
C1: A run asked to stay in the background takes neither the screen, the keyboard nor the mouse pointer.
C2: A test player still plays such a run.
AC1: With `ARENAVM_BACKGROUND` set, no viewer or menu of any game holds, hides or moves the pointer, whatever the options.
AC2: Without it, the game holds the mouse for mouse look as before.
