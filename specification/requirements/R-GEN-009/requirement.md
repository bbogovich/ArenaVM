---
id: R-GEN-009
title: Full screen belongs to the game
status: active
version: 0.10.2
rev: 1
page: HOME
slot: requirements
order: 45
hash: 62d637f334b8
source: [F-GEN-1]
requires: [R-GEN-008]
---

C1: While a game holds the pointer in full screen on macOS, moving the mouse to an edge of the screen MUST NOT bring up the Dock or the menu bar.
C2: In a window, and after leaving full screen, the Dock and the menu bar MUST behave as macOS sets them.
V1: The Dock or the menu bar slides in while the player looks around.
