---
id: F-GEN-1
title: Supported games are kept apart
status: active
version: 0.2.0
rev: 0
page: HOME
slot: features
order: 10
hash: 008be6565319
source: [SRC-2]
---

G1: Work on one game must not be able to change or break another.
C1: Everything particular to one game lives in that game's own package.
C2: The shared engine works from what the active game declares, not from which game it is.
AC1: A reader finds all of a game's code, tools, documents and test routes under that game's name.
AC2: Removing one game's package leaves shared code that names nothing from it.
<!-- file: prose.md -->
**Problem.** Alice's code is still called from about 20 shared files, and the shared game loop calls Elite Force II's
rules directly, so a third game would run with rules that aren't its own.

**Change.** Each game declares what differs; shared code asks the active game. The developer: "important to keep the
supported games safely separated so not optional" (SRC-2).
