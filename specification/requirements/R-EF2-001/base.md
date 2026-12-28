---
id: R-EF2-001
title: Weak levels are survivable
status: active
version: 0.2.0
rev: 0
page: HOME
slot: requirements
order: 80
hash: 1574ee27f6f7
source: [F-EF2-1]
requires: [R-GEN-003]
---

C1: Each campaign level's recorded route MUST finish in at least four of six plays with a player who can die.
C2: Each route's header MUST state its odds and their date.
V1: A route's plays, on six seeds at a fair frame rate, finish fewer than four times.
<!-- file: TC-1.md -->
---
id: TC-1
title: Six plays
verifies: [C1, C2]
---

Six seeds, never shown, none starved. Below the mark on 2026-12-28: m11l1a (1 of 12, at the slope before the cave), m4l2b (never whole), m8l1b and m11l3a (middling).
<!-- file: prose.md -->
**Requirement.** Each campaign level's recorded route MUST finish in at least four of six plays with a player who can die.

**Rationale.** It serves F-EF2-1.

**Verification.** It fails when: a route's plays, on six seeds at a fair frame rate, finish fewer than four times.
