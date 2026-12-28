**Requirement.**

- The engine MUST read a game from the `.pk3` archives of the folder that `--data` names, or else of the remembered folder (M-GEN-003), without unpacking them.
- When the data folder holds no archive directly, the engine MUST take those of every folder named `base` up to five levels below it.
- When two archives hold the same file, the one later by name MUST win, and file names MUST match whatever their case.
- The engine MUST choose the game from the format of the data's first map: `FAKK` Alice, `EF2!` Elite Force II, `IBSP` the Quake III family; it MUST refuse any other.
- When a packaged app has no game inside, is opened with no arguments and remembers no folder that exists, it MUST open setup (R-GEN-007), and MUST end with "No game folder was chosen." if setup is left without one.
- `tools/build_bundle.py --game <ef2, alice or q3>` MUST make a signed macOS app: with `--data`, one holding a copy of the data without its saves and a notice that it is for local use only; with `--no-data`, one with no game.
- The repository MUST NOT hold game data, and the engine MUST NOT run or load an original game's program.

**Rationale.** It serves F-GEN-3: the engine brings the program and the player brings the game.

**Verification.** It fails when:

- A game has to be unpacked, or a later archive's file does not replace an earlier one.
- A game's data starts another game's rules, or a built app holds no notice or cannot find its data.
