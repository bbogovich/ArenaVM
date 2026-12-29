---
id: TC-2
title: A fight
verifies: [C1, C2, C4, C5]
---

The drives `scripts/drives/ef/fight-*.drive`, on `borg2`, `borg3`, `scav3b` and `_holodeck_temple`: Borg, Hirogen and Klingons attack, are killed, and kill a player who stands still; the crew shoot a Borg that attacks them. A unit test in `src/games/ef1/fights_tests.rs` kills the last one a spawner brings, and its `closetarget` goes off.
