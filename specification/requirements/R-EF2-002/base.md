---
id: R-EF2-002
title: Remaining Elite Force II gaps are closed
status: active
version: 0.2.0
rev: 0
page: HOME
slot: requirements
order: 90
hash: e794f7d90696
source: [F-EF2-1]
requires: [R-GEN-003]
---

C1: `max_inactive_time`, puzzle `key` and `newline`, and m8l2a's `putawayweapon`, `disableuseweapon` and `turntowardsentity` MUST do what the original does, or be listed as known gaps with the reason.
C2: The secret levels, `ent-training4` and the visits' untried choices MUST have been played.
V1: One of them is neither done nor listed.
<!-- file: TC-1.md -->
---
id: TC-1
title: Commands
verifies: [C1]
---

A unit test per command from its rule in the game DLL (`docs/games/ef2/DLL_TASKS.md`).
<!-- file: TC-2.md -->
---
id: TC-2
title: Unplayed content
verifies: [C2]
---

A recorded route each, finished once.
<!-- file: prose.md -->
**Requirement.** `max_inactive_time`, puzzle `key` and `newline`, and m8l2a's `putawayweapon`, `disableuseweapon` and `turntowardsentity` MUST do what the original does, or be listed as known gaps with the reason.

**Rationale.** It serves F-EF2-1.

**Verification.** It fails when: one of them is neither done nor listed.
