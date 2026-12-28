---
id: R-ALICE-001
title: Alice runs on her own game code
status: active
version: 0.3.2
rev: 0
page: HOME
slot: requirements
order: 76
hash: 05e078d5bdd0
source: [F-ALICE-1]
requires: [R-GEN-005]
constrained_by: [A-ALICE-001, A-GEN-001]
reverse_engineered: true
---

C1: With Alice's data, the engine MUST run Looking Glass's game loop from her package, except to extract.
C2: When run with `--validate-all`, the engine MUST read every map, build its collision, read every image and material,
  and end with `PASS`, or fail.
C3: The player's ledge catching and hanging MUST apply to Alice and to no other game.
C4: Alice's saves MUST be written in format 12 and MUST be read from formats 1 to 12 (M-ALICE-001).
V1: Alice's data opens in the shared loop, or `--validate-all` passes a map that can't be read.
V2: Another game's player hangs from a ledge, or a save Looking Glass made no longer loads.
