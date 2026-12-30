---
id: TC-7
title: Teleporters, places, chance, ledges and dropped weapons
verifies: [C3, C11, C12, C13, C14]
---

Unit tests in `src/arena/teleports.rs` (only while it is on), `src/games/ef1/level/jumping.rs` (at once, unless
another is there; one there is meant before one to come), `src/games/ef1/whereabouts.rs` (a place by its name, one target by chance), `src/games/ef1/level.rs` (a
tag faces its target) and `src/movement.rs` (a jump steps up at its height and not while it rises), and
`src/games/ef1/level/dropping.rs` (a dropped weapon comes to lie on the floor, is still there after a load, and sets off its target once taken).
