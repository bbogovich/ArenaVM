---
id: UC-GEN-02
title: Open a map from the list of maps
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
serves: [F-EF-1]
persona: all
screens: [SCR-GEN-01, SCR-GEN-02]
reverse_engineered: true
hash: 4d080af23b81
pins: [definition@0.3.1]
---

G1: See any map of the game's data.
P1: Game data that brings no main menu of its own, such as the first Elite Force's; or, in any map, developer mode is on.
T1: The app starts with no map named, or the player presses the backquote key in developer mode.
S1: The list of maps opens (SCR-GEN-01).
S2: The player narrows it by typing and picks a map.
S3: The map is loaded and shown from its player start (SCR-GEN-02).
X1: S1 — `--map <name>` or `--map <name>$<spot>` was given → the list is skipped and that map opens, at the named player start if any.
X2: S1 — the data holds no maps → the app ends with "No maps in the game data".
X3: S1 — `--map` names a map that isn't there → the app ends with "No map named <name>".
O1: The player stands in the chosen map. Nothing is recorded.
W1: `--list` prints the map names.
<!-- file: prose.md -->
The first Elite Force's test app opens on this list: its data has no menu files the engine reads.
