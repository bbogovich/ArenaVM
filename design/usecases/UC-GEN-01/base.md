---
id: UC-GEN-01
title: Start a packaged app on your own copy of a game
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
serves: [F-GEN-3]
persona: all
screens: [DLG-GEN-01]
reverse_engineered: true
hash: 0d137e8c502e
pins: [definition@0.3.1]
---

G1: Start the game from the copy the player owns, with as few questions as possible.
P1: A macOS app made by `tools/build_bundle.py`, with a copy of the game inside it or with none.
T1: The player opens the app.
S1: The app uses its game's folder under `~/Library/Application Support/ArenaVM/`, which every version of that app shares.
S2: An app with the game inside opens on that copy and asks nothing.
S3: An app with no game inside asks for the game folder (DLG-GEN-01) and remembers the answer.
S4: The game is chosen from the data and started.
X1: S3 — the remembered folder still exists → nothing is asked.
X2: S3 — the player cancels the chooser → the app ends; "No game folder was chosen." goes to the error output only, so a launch from Finder shows no message.
X3: S4 — the chosen folder holds no game archives → the start goes on into Alice's own start-up code; the folder stays remembered and is not asked for again while it exists.
X4: S4 — the archives hold no map → the app ends with "The game data contains no maps".
O1: The game is running from the player's copy; only the folder's path is stored.
W1: From a terminal, `--data <base folder>`, or a path in `private/data-path.txt`.
<!-- file: prose.md -->
The first run of an app. A build run from a terminal asks nothing; it takes its folder from the command line or from `private/data-path.txt`. An app made with no game inside has not been tried (F-GEN-3 N1).
