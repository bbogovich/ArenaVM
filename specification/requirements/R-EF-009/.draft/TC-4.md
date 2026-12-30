---
id: TC-4
title: Ladders, followers and what breaks
verifies: [C4, C7, C8, C9]
---

Unit tests in `src/games/ef1/characters.rs` (who joins the squad follows and fights beside the player,
until told otherwise), `src/games/ef1/things_tests.rs` (a brush breaks by hits and by its name) and
`src/collision.rs` (a ladder is found where the maps mark a brush as one, and by the middle of the body), `src/arena/script/yielding.rs` (a companion steps out of the way, and not into a wall).
