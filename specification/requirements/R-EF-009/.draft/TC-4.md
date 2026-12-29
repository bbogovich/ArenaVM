---
id: TC-4
title: Ladders, followers, trains and what breaks
verifies: [C4, C7, C8, C9, C10]
---

Unit tests in `src/games/ef1/characters.rs` (who joins the squad follows and fights beside the player,
until told otherwise), `src/games/ef1/things_tests.rs` (a brush breaks by hits and by its name),
`src/games/ef1/level/trains.rs` (a train goes round its corners, carries who stands on it and is saved) and
`src/collision.rs` (a ladder is found where the maps mark a brush as one).
