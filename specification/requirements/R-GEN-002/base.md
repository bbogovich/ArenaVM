---
id: R-GEN-002
title: Elite Force II's rules are its own package
status: active
version: 0.2.0
rev: 0
page: HOME
slot: requirements
order: 20
hash: 29fa68482cec
source: [F-GEN-1]
requires: [R-GEN-001]
---

C1: Rules, names and values that only Elite Force II has MUST live in `src/games/ef2/`.
C2: A game that declares no such rule MUST run the shared game loop without it.
V1: With another game's data the loop uses an Elite Force II model, sound, weapon or armour rule.
<!-- file: TC-1.md -->
---
id: TC-1
title: Another game runs without Elite Force II's rules
verifies: [C1, C2]
---

Unit tests run the loop's hooks with a profile that declares none: no stand-in model, door sound, adaptive armour or dissolving effect is asked for.
<!-- file: prose.md -->
**Requirement.** Rules, names and values that only Elite Force II has MUST live in `src/games/ef2/`.

**Rationale.** It serves F-GEN-1.

**Verification.** It fails when: with another game's data the loop uses an Elite Force II model, sound, weapon or armour rule.
