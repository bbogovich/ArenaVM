---
id: R-GEN-008
title: A background run leaves the screen and the pointer alone
status: active
version: 0.5.0
rev: 0
page: HOME
slot: requirements
order: 39
hash: b5947c6fad7a
source: [F-GEN-6]
---

C1: With `ARENAVM_BACKGROUND` set to anything but `0`, the engine MUST NOT hold, hide or move the pointer, in any game's
  viewer or menu and with any options.
C2: Source files other than `src/background.rs` MUST NOT call the window library's or the system's pointer functions,
  and the unit tests MUST fail when one does.
C3: In a background run the mouse MUST NOT turn the view, and a drive MUST play as in any other run.
C4: Without the variable, or with `0`, the engine MUST hold and hide the pointer for mouse look as it did before.
C5: On macOS a background run's window MUST NOT be put on screen, or with `behind` only behind the others, and the run
  MUST NOT take the keyboard or show a Dock icon.
V1: A background run disconnects, hides or moves the developer's pointer.
V2: A new call reaches the pointer past the one decision, and the tests pass.
V3: A drive no longer finishes in the background, or an ordinary run no longer holds the mouse.
