---
id: TC-3
title: Where the opening scripts put the player
verifies: [C1]
---

Unit tests in `src/games/ef1/start.rs`: a move of the player after a cut scene begins, in any script the map opens with, comes before the map's own start; one with no cut scene before it, or in a damaged or self-calling script, does not.
