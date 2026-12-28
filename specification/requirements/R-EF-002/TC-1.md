---
id: TC-1
title: Walk check
verifies: [C1, C2]
---

`--arena-walk-check` on the GOG data; 101 of 104 pass on 2026-12-28. The three others drop the player through something the map puts under them: borg5 and dn2 through a `func_usable` platform, which is not yet solid, and dn8 through a lift whose collision is not yet placed at its origin. The maps where the data does not tell where play begins are listed in the code's `docs/games/ef/README.md`.

The command exits successfully even when maps fail, so its printed list is what is judged.
