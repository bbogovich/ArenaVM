---
id: UC-GEN-04
title: Export a game's content and check its data from the command line
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
serves: [F-GEN-4, F-EF-1, F-GEN-2]
persona: all
screens: []
reverse_engineered: true
hash: c40d96987491
pins: [definition@0.3.1]
---

G1: Take maps, models and files out of the player's copy, or check that the engine reads them, without opening a window.
P1: The player's game data, given with `--data` or remembered.
T1: A command typed in a terminal.
S1: To export, run `--extract map <name|all>`, `--extract model <name|all>` or `--extract files`, with `--out <folder>`; `--lighting original|relight`, `--anims <list>` and `--unit-scale <metres per unit>` adjust it.
S2: To check, run `--arena-check`, `--arena-walk-check`, `--arena-script-check` or `--arena-save-check`.
S3: Read the lines printed per map and the totals.
X1: S1 — `--out` is missing → "--extract needs --out <folder>".
X2: S2 — a map fails the load check → it is named with FAIL and the command ends with an error.
X3: S2 — the walk check finds maps with no footing → they are listed, and the command still ends successfully.
X4: S2 — the data is Alice's → these checks are not offered; her own command line reads it (`--validate-all`).
O1: Exports hold a notice and a manifest naming each file's source (F-GEN-4.AC2). The checks record nothing.
