---
id: TC-8
title: The floating mines
verifies: [C14]
---

Unit tests in `src/games/ef1/mines_tests.rs` (a mine drifts by its place; it goes after a player who comes near
and goes off on him, and leaves one too far from its place; shot, it goes off a moment later and sets off the one
by it; the Etherians do not set their mines off).
