---
id: R-GEN-002
title: Elite Force II's rules are its own package
status: active
version: 0.3.2
rev: 1
page: HOME
slot: requirements
order: 20
hash: 060db6f3a879
source: [F-GEN-1]
requires: [R-GEN-001]
---

C1: Rules, names and values that only Elite Force II has MUST live in `src/games/ef2/`.
C2: A game that declares no such rule MUST run the shared game loop without it.
V1: With another game's data the loop uses an Elite Force II model, sound, weapon or armour rule.
