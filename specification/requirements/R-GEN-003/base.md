---
id: R-GEN-003
title: Behaviour is unchanged by the separation
status: active
version: 0.2.0
rev: 0
page: HOME
slot: requirements
order: 30
hash: 52e094423ad4
source: [F-GEN-1]
requires: [R-GEN-001]
---

C1: Moving a rule into a game's package MUST NOT change how that game plays, looks or saves.
V1: The gate or a recorded route fails after a move that passed before it.
<!-- file: TC-1.md -->
---
id: TC-1
title: Gate and routes
verifies: [C1]
---

`sh scripts/check.sh` with all three games' data; recorded routes replayed when collision, doors or Use were touched; captures of three Alice levels compared when rendering was.
<!-- file: prose.md -->
**Requirement.** Moving a rule into a game's package MUST NOT change how that game plays, looks or saves.

**Rationale.** It serves F-GEN-1.

**Verification.** It fails when: the gate or a recorded route fails after a move that passed before it.
