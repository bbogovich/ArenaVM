---
id: M-GEN-001
title: Saved game of the shared loop
status: active
version: 0.3.2
rev: 0
page: HOME
slot: model
order: 10
hash: 4d836077b7d8
reverse_engineered: true
---

F1: name: text · key — `quick`, `auto`, or `save001` upwards; the file is `<home>/saves/<game>/<name>.json`
F2: version: integer — 1; a file of another version is refused
F3: map: text — the level the save is of
F4: player: position, view angles, health, armour, weapons, ammunition and clips
F5: entities: list — each entity's place, size, look, solidity, motion, timers, threads and, for a character, its state
F6: scripts: the running threads and the level and game variables
F7: kept: map name to saved game — the levels left earlier and kept to come back to, written as `joined`
F8: effects: objectives, collectibles, screens, lights, weather, fog, camera and other state the scripts set
I1: A save MUST hold no game content beyond names and state; the level's data rebuilds the rest.
I2: A save MUST be written to a temporary file and renamed into place.
I3: A field added later MUST have a default, so that an older save still loads (R-GEN-004).
