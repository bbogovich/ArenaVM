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
<!-- file: TC-1.md -->
---
id: TC-1
title: Census
verifies: [C1]
---

A check reads every `.ibi` in the data and counts the commands by kind; none is unknown.
<!-- file: TC-2.md -->
---
id: TC-2
title: Running
verifies: [C2, C3]
---

Unit tests run small made-up scripts; the tutorial's first scripted events are played unseen.
<!-- file: prose.md -->
**Requirement.** Compiled ICARUS scripts (`.ibi`) MUST be read, and every command in the data identified.

**Rationale.** It serves F-EF-2.

**Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen.
