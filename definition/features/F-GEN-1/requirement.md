---
id: F-GEN-1
title: Supported games are kept apart
status: active
version: 0.3.1
rev: 1
page: HOME
slot: features
order: 10
hash: e4cf3935217d
source: [SRC-2]
---

G1: Work on one game must not be able to change or break another.
C1: Everything particular to one game lives in that game's own package.
C2: The shared engine works from what the active game declares, not from which game it is.
AC1: A reader finds all of a game's code, tools, documents and test routes under that game's name.
AC2: The gate's boundary check passes with an empty list of exceptions: no shared source file names a game's package,
  apart from the entry point's one call that starts a game with code of its own.
AC3: Moving a rule into a game's package changes nothing in how that game plays, looks or saves: the gate and the
  recorded routes pass as they did before.
