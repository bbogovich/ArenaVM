---
id: R-GEN-005
title: A game is played from the player's own copy
status: active
version: 0.3.2
rev: 0
page: HOME
slot: requirements
order: 36
hash: ae14c76dc7ae
source: [F-GEN-3]
constrained_by: [A-GEN-001, A-GEN-002, A-GEN-009]
design: [DLG-GEN-01]
reverse_engineered: true
---

C1: The engine MUST read a game from the `.pk3` archives of the folder that `--data` names, or else of the remembered
  folder (M-GEN-003), without unpacking them.
C2: When the data folder holds no archive directly, the engine MUST take those of every folder named `base` up to five
  levels below it.
C3: When two archives hold the same file, the one later by name MUST win, and file names MUST match whatever their case.
C4: The engine MUST choose the game from the format of the data's first map: `FAKK` Alice, `EF2!` Elite Force II,
  `IBSP` the Quake III family; it MUST refuse any other.
C5: When a packaged app has no game inside, is opened with no arguments and remembers no folder that exists, it MUST ask
  for the folder, and MUST end with "No game folder was chosen." if none is chosen.
C6: `tools/build_bundle.py --game <ef2, alice or q3>` MUST make a signed macOS app: with `--data`, one holding a copy of
  the data without its saves and a notice that it is for local use only; with `--no-data`, one with no game.
C7: The repository MUST NOT hold game data, and the engine MUST NOT run or load an original game's program.
V1: A game has to be unpacked, or a later archive's file does not replace an earlier one.
V2: A game's data starts another game's rules, or a built app holds no notice or cannot find its data.
<!-- file: TC-1.md -->
---
id: TC-1
title: Archives are read, the later winning
verifies: [C1, C3]
---

`later_pack_wins_and_paths_are_case_insensitive` in `src/assets.rs`.
<!-- file: TC-M1.md -->
---
id: TC-M1
title: Discovery, detection and the first launch
verifies: [C2, C4, C5]
---

Manual; no automated test (see the audit's test issue). Point `--data` at a folder with `base` folders below it; run
`--list` with each game's data; open an app built with `--no-data` and cancel the chooser.
<!-- file: TC-M2.md -->
---
id: TC-M2
title: Building an app, and no game content
verifies: [C6, C7]
---

Manual. `python3 tools/build_bundle.py --game ef2 --data <folder>` builds, signs and verifies the app; its `Resources`
hold `game-id.txt`, `game-data/base` and `LOCAL-USE-ONLY.txt`. `python3 tools/check_source.py` reports no disallowed
path or binary in the repository.
<!-- file: prose.md -->
**Requirement.**

- The engine MUST read a game from the `.pk3` archives of the folder that `--data` names, or else of the remembered folder (M-GEN-003), without unpacking them.
- When the data folder holds no archive directly, the engine MUST take those of every folder named `base` up to five levels below it.
- When two archives hold the same file, the one later by name MUST win, and file names MUST match whatever their case.
- The engine MUST choose the game from the format of the data's first map: `FAKK` Alice, `EF2!` Elite Force II, `IBSP` the Quake III family; it MUST refuse any other.
- When a packaged app has no game inside, is opened with no arguments and remembers no folder that exists, it MUST ask for the folder, and MUST end with "No game folder was chosen." if none is chosen.
- `tools/build_bundle.py --game <ef2, alice or q3>` MUST make a signed macOS app: with `--data`, one holding a copy of the data without its saves and a notice that it is for local use only; with `--no-data`, one with no game.
- The repository MUST NOT hold game data, and the engine MUST NOT run or load an original game's program.

**Rationale.** It serves F-GEN-3: the engine brings the program and the player brings the game.

**Verification.** It fails when:

- A game has to be unpacked, or a later archive's file does not replace an earlier one.
- A game's data starts another game's rules, or a built app holds no notice or cannot find its data.
