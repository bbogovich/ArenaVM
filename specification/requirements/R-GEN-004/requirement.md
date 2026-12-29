---
id: R-GEN-004
title: A restored level is as it was saved
status: active
version: 0.11.21
rev: 2
page: HOME
slot: requirements
order: 35
hash: 271bb901d4ee
source: [F-GEN-2]
reverse_engineered: true
---

C1: Loading a save MUST restore each entity's name, place, size, look, solidity, motion, path, timers and script threads as they were saved.
C2: The save check MUST compare every level's saved state with the restored one, name each difference, and exit non-zero when any level differs.
C3: A save written before a kind of state was kept MUST still load, with that state starting afresh.
C4: The save check MUST find no difference in any Elite Force II level that has a script.
V1: Something in a level is moved, resized, stopped or lost by saving and loading.
V2: A loss is put into the load and the check passes, or doesn't name it.
V3: An older save is refused or fails to load for want of a newer field.
V4: The check reports a level that differs.
