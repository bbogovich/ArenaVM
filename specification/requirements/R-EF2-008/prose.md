**Requirement.** The game tells the player on its own screens what was taken, that there are new objectives and who is speaking,
and its options screen changes the radar's view.

**Rationale.** The game has these screens and ArenaVM drew none of them (issue #60). Which screen shows what, and for how long,
comes from the game's files and static reading of the original program; MENUS.md says which screens are not shown and why.

**Verification.** Unit tests hold the timing, the settings and the words; captures of the levels show the screens.
