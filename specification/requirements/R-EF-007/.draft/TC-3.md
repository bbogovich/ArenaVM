---
id: TC-3
title: Script
verifies: [C12, C13]
---

Unit tests in `src/games/ef1/script_arms/tests.rs`: a weapon named is given, filled and taken out;
`WP_NONE` and `drop` empty the hands; armour is set, and no higher than the player may have. `src/games/ef1/things_tests.rs`: a script
that gives 999 health leaves the player with 100, and one that sets 50 leaves 50.
