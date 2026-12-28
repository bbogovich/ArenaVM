---
id: R-EF-002
title: Every Elite Force map gives the player footing
status: active
version: 0.2.0
rev: 0
page: HOME
slot: requirements
order: 50
hash: efb21238bd31
source: [F-EF-1]
requires: [R-EF-001]
---

C1: A player who starts a map MUST stand on its floor at a start the map provides.
C2: Walking MUST NOT take the player out of the map.
V1: `--arena-walk-check` lists a map for lack of room at every start, or for leaving the map.
<!-- file: TC-1.md -->
---
id: TC-1
title: Walk check
verifies: [C1, C2]
---

`--arena-walk-check` on the GOG data; 92 of 104 pass on 2026-12-28. The 12 others: borg210, ctf_and1, ctf_breach, ctf_kln2, ctf_neptune, ctf_stasis, ctf_thebunkerv2, ctf_voy2, hm_altar, hm_for2, hm_temple, hm_voy3. A map whose cause is its own is listed with it.
<!-- file: prose.md -->
**Requirement.** A player who starts a map MUST stand on its floor at a start the map provides.

**Rationale.** It serves F-EF-1.

**Verification.** It fails when: `--arena-walk-check` lists a map for lack of room at every start, or for leaving the map.
