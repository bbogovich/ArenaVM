---
id: R-GEN-009
title: Full screen belongs to the game
status: active
version: 0.10.0
rev: 0
page: HOME
slot: requirements
order: 45
hash: 61b84281544c
source: [F-GEN-1]
requires: [R-GEN-008]
---

C1: While a game holds the pointer in full screen on macOS, moving the mouse to an edge of the screen MUST NOT bring up the Dock or the menu bar.
C2: In a window, and after leaving full screen, the Dock and the menu bar MUST behave as macOS sets them.
V1: The Dock or the menu bar slides in while the player looks around.
<!-- file: TC-1.md -->
---
id: TC-1
title: What the window asks for
verifies: [C1, C2]
---

A test checks which presentation the window asks of macOS in full screen and in a window.
<!-- file: TC-M1.md -->
---
id: TC-M1
title: By hand
verifies: [C1, C2]
---

In full screen, look down hard and push the mouse against each edge; then leave full screen and check the Dock.
<!-- file: prose.md -->
**Requirement.** The Dock and the menu bar stay away in full screen.

**Rationale.** The user saw the Dock appear in Elite Force II on moving the mouse down.

**Verification.** It fails when either slides in while the player looks around.
