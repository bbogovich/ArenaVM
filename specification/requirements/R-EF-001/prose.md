**Requirement.** With Elite Force's data the app MUST open on a list of its maps and start the one chosen.

**Rationale.** It serves F-EF-1.

As built (#58), the list's first row is "New Game", which starts `borg1`, and every start from the list asks for the skill. The names are
those of `ext_data/sp_buttontext.dat`, paired with the three skills by their order (assumed). The data's fourth, "EASY, FOR CADETS",
is not offered. `--map`, a loaded save and the developer list don't ask.

**Verification.** It fails when: the app opens a map unasked, or shares a folder with another game.
