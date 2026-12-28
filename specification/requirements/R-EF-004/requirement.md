---
id: R-EF-004
title: Elite Force's level scripts run
status: active
version: 0.2.0
rev: 0
page: HOME
slot: requirements
order: 70
hash: 4e061d42e318
source: [F-EF-2]
requires: [R-EF-003]
---

C1: Compiled ICARUS scripts (`.ibi`) MUST be read, and every command in the data identified.
C2: A level's start, use and trigger scripts MUST run in their order, with waits, tasks and signals.
C3: Doors, movers, sounds and cameras MUST follow the scripts; a command not yet done MUST be reported once and skipped.
V1: A script of the game's data can't be read, or a scripted door or scene doesn't happen.
